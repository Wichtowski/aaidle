#![forbid(unsafe_code)]

use std::sync::Arc;

use aidle_api::{config::AppConfig, db, error::AppResult};
use serde::Deserialize;
use sqlx::SqliteConnection;
use time::OffsetDateTime;
use time::{Date, format_description::FormatItem, macros::format_description};

const MODELS: &str = include_str!("../../../../data/classic.seed.json");
const EMOJI: &str = include_str!("../../../../data/emoji.seed.json");
const TIMELINE_MODELS: &str = include_str!("../../../../data/timeline.seed.json");
const DATE_FORMAT: &[FormatItem<'static>] = format_description!("[year]-[month]-[day]");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeedModel {
    id: String,
    name: String,
    min_pool: Option<i64>,
    provider: Option<String>,
    country: Option<String>,
    family: Vec<String>,
    categories: Vec<String>,
    input_modalities: Option<Vec<String>>,
    output_modalities: Option<Vec<String>>,
    use_cases: Option<Vec<String>>,
    reasoning_support: Option<String>,
    weight_availability: Option<String>,
    release_date: Option<String>,
    context_window_tokens: Option<i64>,
    aliases: Option<Vec<String>>,
    #[serde(default)]
    category_details: serde_json::Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeedTimelineItem {
    id: String,
    kind: String,
    name: String,
    min_pool: i64,
    provider: String,
    categories: Vec<String>,
    release_date: String,
    year_annotation: Option<String>,
    source_url: Option<String>,
    #[serde(default = "default_true")]
    active: bool,
}

fn default_true() -> bool {
    true
}

fn valid_release_date(value: &str) -> bool {
    if value.len() == 4 {
        return value.as_bytes().iter().all(u8::is_ascii_digit) && value != "0000";
    }
    Date::parse(value, DATE_FORMAT).is_ok()
}

fn validate_timeline_item(item: &SeedTimelineItem) -> AppResult<()> {
    if !valid_release_date(&item.release_date) {
        return Err(aidle_api::error::AppError::config(format!(
            "Timeline item {} has an invalid release date",
            item.id
        )));
    }
    if !matches!(item.kind.as_str(), "model" | "event") {
        return Err(aidle_api::error::AppError::config(format!(
            "Timeline item {} has an invalid kind",
            item.id
        )));
    }
    Ok(())
}

#[tokio::main]
async fn main() -> AppResult<()> {
    dotenvy::dotenv().ok();
    run(Arc::new(AppConfig::from_env()?)).await
}

async fn run(config: Arc<AppConfig>) -> AppResult<()> {
    let pool = db::connect(&config).await?;
    db::migrate(&pool).await?;
    seed(pool).await
}

async fn seed(pool: sqlx::SqlitePool) -> AppResult<()> {
    seed_data(pool, MODELS, TIMELINE_MODELS, EMOJI).await
}

async fn seed_data(
    pool: sqlx::SqlitePool,
    models_json: &str,
    timeline_json: &str,
    emoji_json: &str,
) -> AppResult<()> {
    let models: Vec<SeedModel> = serde_json::from_str(models_json)?;
    let now = OffsetDateTime::now_utc()
        .unix_timestamp_nanos()
        .div_euclid(1_000_000) as i64;
    let mut transaction = pool.begin().await?;
    for model in &models {
        seed_model(&mut transaction, model, now).await?;
    }
    let timeline_items: Vec<SeedTimelineItem> = serde_json::from_str(timeline_json)?;
    sqlx::query("DELETE FROM timeline_items")
        .execute(&mut *transaction)
        .await?;
    for item in &timeline_items {
        validate_timeline_item(item)?;
        sqlx::query(
            "INSERT INTO timeline_items \
             (id, item_kind, model_id, name, provider_key, categories_json, min_pool_rank, \
              release_date, year_annotation, source_url, is_active, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&item.id)
        .bind(&item.kind)
        .bind((item.kind == "model").then_some(&item.id))
        .bind(&item.name)
        .bind(slug(&item.provider))
        .bind(serde_json::to_string(&item.categories)?)
        .bind(item.min_pool.clamp(0, 2))
        .bind(&item.release_date)
        .bind(&item.year_annotation)
        .bind(&item.source_url)
        .bind(item.active)
        .bind(now)
        .execute(&mut *transaction)
        .await?;
    }
    let emoji: Vec<aidle_api::domain::emoji::VisualClueEntity> = serde_json::from_str(emoji_json)?;
    aidle_api::domain::emoji::validate_seed(&emoji)?;
    for entity in emoji {
        sqlx::query(
            "INSERT INTO visual_clue_entities \
             (id, name, aliases_json, entity_kind, categories_json, min_pool, entity_json, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, aliases_json = excluded.aliases_json, \
             entity_kind = excluded.entity_kind, categories_json = excluded.categories_json, \
             min_pool = excluded.min_pool, entity_json = excluded.entity_json, updated_at = excluded.updated_at",
        )
        .bind(&entity.id)
        .bind(&entity.name)
        .bind(serde_json::to_string(&entity.aliases)?)
        .bind(match &entity.entity_kind {
            aidle_api::domain::emoji::EntityKind::Emoji => "emoji",
            aidle_api::domain::emoji::EntityKind::Architecture => "architecture",
            aidle_api::domain::emoji::EntityKind::Algorithm => "algorithm",
            aidle_api::domain::emoji::EntityKind::Operator => "operator",
            aidle_api::domain::emoji::EntityKind::Technology => "technology",
        })
        .bind(serde_json::to_string(&entity.categories)?)
        .bind(i64::from(entity.min_pool))
        .bind(serde_json::to_string(&entity)?)
        .bind(now)
        .execute(&mut *transaction)
        .await?;
    }
    aidle_api::repository::releases::record(&mut transaction, models_json, now).await?;
    transaction.commit().await?;
    println!(
        "Seeded {} Classic models and {} Timeline items.",
        models.len(),
        timeline_items.len()
    );
    Ok(())
}

async fn seed_model(
    connection: &mut SqliteConnection,
    model: &SeedModel,
    now: i64,
) -> AppResult<()> {
    let provider_name = model.provider.as_deref().unwrap_or("Unknown");
    let provider_id = slug(provider_name);
    let primary_family = model.family.first();
    let family_id = primary_family.map(|family| format!("{provider_id}-{}", slug(family)));
    sqlx::query(
        "INSERT INTO providers (id, name, slug, country_code, is_active, created_at, updated_at) \
         VALUES (?, ?, ?, ?, 1, ?, ?) ON CONFLICT(id) DO UPDATE SET name = excluded.name, \
         country_code = excluded.country_code, updated_at = excluded.updated_at",
    )
    .bind(&provider_id)
    .bind(provider_name)
    .bind(&provider_id)
    .bind(country_code(model.country.as_deref()))
    .bind(now)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    if let (Some(family), Some(family_id)) = (primary_family, &family_id) {
        sqlx::query(
            "INSERT INTO model_families (id, provider_id, name, slug, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO NOTHING",
        )
        .bind(family_id)
        .bind(&provider_id)
        .bind(family)
        .bind(slug(family))
        .bind(now)
        .bind(now)
        .execute(&mut *connection)
        .await?;
    }
    let release_year = model
        .release_date
        .as_deref()
        .and_then(|date| date.get(..4))
        .and_then(|year| year.parse::<i64>().ok());
    sqlx::query(
        "INSERT INTO models (id, provider_id, family_id, family_tokens_json, name, slug, release_date, release_year, context_window_tokens, \
         open_weights, local_execution, reasoning_support, status, is_guessable, verified_at, source_label, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'unknown', ?, 'active', 1, 'seeded', 'Seed data', ?, ?) \
         ON CONFLICT(id) DO UPDATE SET provider_id = excluded.provider_id, family_id = excluded.family_id, family_tokens_json = excluded.family_tokens_json, \
         name = excluded.name, release_date = excluded.release_date, release_year = excluded.release_year, \
         context_window_tokens = excluded.context_window_tokens, open_weights = excluded.open_weights, \
         reasoning_support = excluded.reasoning_support, updated_at = excluded.updated_at",
    )
    .bind(&model.id)
    .bind(&provider_id)
    .bind(family_id)
    .bind(serde_json::to_string(&model.family)?)
    .bind(&model.name)
    .bind(&model.id)
    .bind(&model.release_date)
    .bind(release_year)
    .bind(model.context_window_tokens)
    .bind(model.weight_availability.as_deref().map(|value| i64::from(u8::from(value == "open"))))
    .bind(model.reasoning_support.as_deref().unwrap_or("unknown"))
    .bind(now)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    sqlx::query(
        "INSERT INTO model_game_metadata \
         (model_id, min_pool_rank, country, weight_availability, category_details_json, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?) \
         ON CONFLICT(model_id) DO UPDATE SET min_pool_rank = excluded.min_pool_rank, \
         country = excluded.country, weight_availability = excluded.weight_availability, \
         category_details_json = excluded.category_details_json, updated_at = excluded.updated_at",
    )
    .bind(&model.id)
    .bind(model.min_pool.unwrap_or(0).clamp(0, 2))
    .bind(&model.country)
    .bind(&model.weight_availability)
    .bind(serde_json::to_string(&model.category_details)?)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    for query in [
        "DELETE FROM model_aliases WHERE model_id=?",
        "DELETE FROM model_categories WHERE model_id=?",
        "DELETE FROM model_input_modalities WHERE model_id=?",
        "DELETE FROM model_output_modalities WHERE model_id=?",
        "DELETE FROM model_use_cases WHERE model_id=?",
    ] {
        sqlx::query(query)
            .bind(&model.id)
            .execute(&mut *connection)
            .await?;
    }
    for alias in model.aliases.as_deref().unwrap_or_default() {
        let normalized = slug(alias);
        sqlx::query(
            "INSERT INTO model_aliases (id, model_id, alias, normalized_alias) VALUES (?, ?, ?, ?) \
             ON CONFLICT(model_id, normalized_alias) DO NOTHING",
        )
        .bind(format!("{}-{normalized}", model.id))
        .bind(&model.id)
        .bind(alias)
        .bind(normalized)
        .execute(&mut *connection)
        .await?;
    }
    seed_relationships(
        connection,
        "categories",
        "model_categories",
        "category_id",
        &model.id,
        &model.categories,
    )
    .await?;
    seed_relationships(
        connection,
        "modalities",
        "model_input_modalities",
        "modality_id",
        &model.id,
        model.input_modalities.as_deref().unwrap_or_default(),
    )
    .await?;
    seed_relationships(
        connection,
        "modalities",
        "model_output_modalities",
        "modality_id",
        &model.id,
        model.output_modalities.as_deref().unwrap_or_default(),
    )
    .await?;
    seed_relationships(
        connection,
        "use_cases",
        "model_use_cases",
        "use_case_id",
        &model.id,
        model.use_cases.as_deref().unwrap_or_default(),
    )
    .await
}

fn relationship_queries(
    dictionary: &str,
    relation: &str,
    relation_column: &str,
) -> AppResult<(&'static str, &'static str)> {
    match (dictionary, relation, relation_column) {
        ("categories", "model_categories", "category_id") => Ok((
            "INSERT INTO categories (id, name, slug) VALUES (?, ?, ?) ON CONFLICT(id) DO NOTHING",
            "INSERT INTO model_categories (model_id, category_id) VALUES (?, ?) ON CONFLICT DO NOTHING",
        )),
        ("modalities", "model_input_modalities", "modality_id") => Ok((
            "INSERT INTO modalities (id, name, slug) VALUES (?, ?, ?) ON CONFLICT(id) DO NOTHING",
            "INSERT INTO model_input_modalities (model_id, modality_id) VALUES (?, ?) ON CONFLICT DO NOTHING",
        )),
        ("modalities", "model_output_modalities", "modality_id") => Ok((
            "INSERT INTO modalities (id, name, slug) VALUES (?, ?, ?) ON CONFLICT(id) DO NOTHING",
            "INSERT INTO model_output_modalities (model_id, modality_id) VALUES (?, ?) ON CONFLICT DO NOTHING",
        )),
        ("use_cases", "model_use_cases", "use_case_id") => Ok((
            "INSERT INTO use_cases (id, name, slug) VALUES (?, ?, ?) ON CONFLICT(id) DO NOTHING",
            "INSERT INTO model_use_cases (model_id, use_case_id) VALUES (?, ?) ON CONFLICT DO NOTHING",
        )),
        _ => Err(aidle_api::error::AppError::config(
            "invalid seed relationship",
        )),
    }
}

async fn seed_relationships(
    connection: &mut SqliteConnection,
    dictionary: &str,
    relation: &str,
    relation_column: &str,
    model_id: &str,
    values: &[String],
) -> AppResult<()> {
    let (dictionary_query, relation_query) =
        relationship_queries(dictionary, relation, relation_column)?;
    for value in values {
        let id = slug(value);
        sqlx::query(dictionary_query)
            .bind(&id)
            .bind(value.replace('-', " "))
            .bind(&id)
            .execute(&mut *connection)
            .await?;
        sqlx::query(relation_query)
            .bind(model_id)
            .bind(id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

fn slug(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut previous_dash = false;
    for character in value.chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            output.push(character);
            previous_dash = false;
        } else if !output.is_empty() && !previous_dash {
            output.push('-');
            previous_dash = true;
        }
    }
    output.trim_end_matches('-').to_owned()
}

fn country_code(country: Option<&str>) -> &'static str {
    match country {
        Some("United States") => "US",
        Some("Canada") => "CA",
        Some("China") => "CN",
        Some("France") => "FR",
        Some("Poland") => "PL",
        _ => "UN",
    }
}

#[cfg(test)]
mod tests;
