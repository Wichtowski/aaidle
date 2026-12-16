use super::ClassicCategory;
use crate::{
    domain::releases::{changed_fields, fingerprint, normalize},
    error::AppResult,
};
use serde_json::Value;
use sqlx::{FromRow, SqliteConnection};
use std::collections::BTreeMap;

pub fn category_id(c: ClassicCategory) -> &'static str {
    if c == ClassicCategory::ObjectDetection {
        "object-detection"
    } else {
        c.path_segment()
    }
}

#[derive(FromRow)]
struct Snapshot {
    model_id: String,
    payload_json: String,
    fingerprint: String,
    is_active: bool,
}

pub async fn record(db: &mut SqliteConnection, source: &str, now: i64) -> AppResult<()> {
    let mut previous: BTreeMap<_, _> =
        sqlx::query_as::<_, Snapshot>("SELECT * FROM catalog_model_snapshots")
            .fetch_all(&mut *db)
            .await?
            .into_iter()
            .map(|s| (s.model_id.clone(), s))
            .collect();
    let baseline = previous.is_empty();
    let run = uuid::Uuid::new_v4().to_string();
    let mut current = BTreeMap::new();
    for model in serde_json::from_str::<Vec<Value>>(source)? {
        let id = model["id"].as_str().unwrap_or_default().to_owned();
        if current.insert(id, normalize(model)).is_some() {
            return Err(crate::error::AppError::validation(
                "duplicate Classic model",
            ));
        }
    }
    for id in previous.keys() {
        current.entry(id.clone()).or_default();
    }
    for (id, new) in current {
        let snapshot = previous.remove(&id);
        let active = !new.is_null();
        let hash = fingerprint(&new);
        if snapshot
            .as_ref()
            .is_some_and(|s| s.is_active == active && (!active || s.fingerprint == hash))
        {
            continue;
        }
        let old: Value = match &snapshot {
            Some(s) => serde_json::from_str(&s.payload_json)?,
            None => Value::Null,
        };
        let kind = match snapshot {
            None => "added",
            Some(_) if !active => "retired",
            Some(s) if !s.is_active => "restored",
            _ => "updated",
        };
        let payload = if active { &new } else { &old };
        if !baseline {
            let fields: Vec<_> = if kind == "updated" {
                changed_fields(&old, &new).into_iter().map(Some).collect()
            } else {
                vec![None]
            };
            for field in fields {
                let event = sqlx::query(
                    "INSERT INTO catalog_change_events
                    (run_id,model_id,model_name,change_type,field_name,previous_value_json,next_value_json,occurred_at)
                    VALUES(?,?,?,?,?,?,?,?)"
                )
                .bind(&run)
.bind(&id)
.bind(payload["name"].as_str())
.bind(kind)
.bind(field)
.bind(field.map(|k|old[k].to_string()))
.bind(field.map(|k|new[k].to_string()))
.bind(now)
.execute(&mut *db)
.await?.last_insert_rowid();
                for category in ClassicCategory::ALL {
                    let Some(slug) = category.catalog_slug() else {
                        continue;
                    };
                    if [&old, &new].iter().any(|p| {
                        p["categories"]
                            .as_array()
                            .is_some_and(|a| a.iter().any(|v| v == slug))
                    }) {
                        sqlx::query("INSERT INTO catalog_change_event_categories VALUES(?,?)")
                            .bind(event)
                            .bind(category_id(category))
                            .execute(&mut *db)
                            .await?;
                    }
                }
            }
        }
        if matches!(kind, "restored" | "retired") {
            sqlx::query("UPDATE models SET status=?,is_guessable=? WHERE id=?")
                .bind(if active { "active" } else { "unavailable" })
                .bind(active)
                .bind(&id)
                .execute(&mut *db)
                .await?;
        }
        sqlx::query(
            "INSERT INTO catalog_model_snapshots VALUES(?,?,?,?,?)
             ON CONFLICT(model_id) DO UPDATE SET payload_json=excluded.payload_json,
             fingerprint=excluded.fingerprint,is_active=excluded.is_active,updated_at=excluded.updated_at"
        )
        .bind(id)
.bind(payload.to_string())
.bind(hash)
.bind(active)
.bind(now)
.execute(&mut *db)
.await?;
    }
    Ok(())
}

#[derive(FromRow, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: i64,
    pub run_id: String,
    pub model_id: String,
    model_name: String,
    change_type: String,
    field_name: Option<String>,
    previous_value: Option<sqlx::types::Json<Value>>,
    next_value: Option<sqlx::types::Json<Value>>,
    occurred_at: i64,
    categories: sqlx::types::Json<Vec<String>>,
    is_read: bool,
}

pub async fn events(
    db: &sqlx::SqlitePool,
    user: Option<&str>,
    category: Option<&str>,
    cursor: Option<i64>,
) -> AppResult<Vec<Event>> {
    Ok(sqlx::query_as(r#"WITH page AS (
        SELECT run_id,model_id,max(id) AS latest FROM catalog_change_events e
        WHERE id < ? AND (? IS NULL OR EXISTS(
            SELECT 1 FROM catalog_change_event_categories WHERE event_id=e.id AND category_id=?))
        GROUP BY run_id,model_id ORDER BY latest DESC LIMIT 21
    )
    SELECT e.*,previous_value_json AS previous_value,next_value_json AS next_value,
        (SELECT json_group_array(category_id) FROM catalog_change_event_categories WHERE event_id=e.id) AS categories,
        EXISTS(SELECT 1 FROM user_catalog_change_reads WHERE event_id=e.id AND user_id=?) AS is_read
    FROM page JOIN catalog_change_events e USING(run_id,model_id)
    ORDER BY latest DESC,e.id DESC"#)
    .bind(cursor.unwrap_or(i64::MAX))
.bind(category)
.bind(category)
.bind(user)
.fetch_all(db)
.await?)
}

pub async fn summary(db: &sqlx::SqlitePool, user: Option<&str>) -> AppResult<(i64, i64)> {
    Ok(sqlx::query_as(
        "SELECT count(*)-(SELECT count(*) FROM user_catalog_change_reads WHERE user_id=?),
         coalesce(max(id),0) FROM catalog_change_events",
    )
    .bind(user)
    .fetch_one(db)
    .await?)
}

pub async fn mark(
    db: &sqlx::SqlitePool,
    user: &str,
    ids: Option<Vec<i64>>,
    through: Option<i64>,
    now: i64,
) -> AppResult<()> {
    sqlx::query(
        "INSERT OR IGNORE INTO user_catalog_change_reads(user_id,event_id,read_at)
         SELECT ?,id,? FROM catalog_change_events
         WHERE id<=? OR id IN (SELECT value FROM json_each(?))",
    )
    .bind(user)
    .bind(now)
    .bind(through)
    .bind(serde_json::to_string(&ids.unwrap_or_default())?)
    .execute(db)
    .await?;
    Ok(())
}
