use super::*;
use repository::{ClassicCategory, releases};
use serde_json::{Value, json};

#[derive(Deserialize)]
pub(super) struct Filter {
    category: Option<String>,
    cursor: Option<i64>,
}

pub(super) async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<Filter>,
) -> AppResult<Json<Value>> {
    if filter.cursor.is_some_and(|c| c < 1)
        || filter.category.as_deref().is_some_and(|id| {
            !ClassicCategory::ALL
                .into_iter()
                .any(|c| c != ClassicCategory::Hardcore && releases::category_id(c) == id)
        })
    {
        return Err(AppError::validation("Invalid category or cursor"));
    }
    let user = optional_authenticated_user(&state, &headers)
        .await?
        .map(|u| u.id);
    let mut events = releases::events(
        &state.db,
        user.as_deref(),
        filter.category.as_deref(),
        filter.cursor,
    )
    .await?;
    let mut groups = 1;
    let end = events.windows(2).position(|pair| {
        if pair[0].run_id != pair[1].run_id || pair[0].model_id != pair[1].model_id {
            groups += 1;
        }
        groups > 20
    });
    let cursor = end.map(|i| {
        events.truncate(i + 1);
        events[i].id
    });
    let (unread, latest) = releases::summary(&state.db, user.as_deref()).await?;
    Ok(Json(
        json!({"events":events,"nextCursor":cursor,"unreadCount":unread,"latestId":latest}),
    ))
}

pub(super) async fn summary(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<Value>> {
    let user = optional_authenticated_user(&state, &headers).await?;
    let (count, latest) =
        releases::summary(&state.db, user.as_ref().map(|u| u.id.as_str())).await?;
    Ok(Json(json!({"unreadCount":count,"latestId":latest})))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Reads {
    event_ids: Option<Vec<i64>>,
    through_id: Option<i64>,
}

pub(super) async fn read(
    State(state): State<AppState>,
    headers: HeaderMap,
    payload: Result<Json<Reads>, JsonRejection>,
) -> AppResult<StatusCode> {
    assert_same_origin_or_bearer(&state, &headers)?;
    assert_csrf_or_bearer(&headers)?;
    let user = authenticated_user(&state, &headers).await?;
    let body = parse_json_payload(payload)?;
    match (&body.event_ids, body.through_id) {
        (Some(ids), None) if (1..=500).contains(&ids.len()) && ids.iter().all(|i| *i > 0) => (),
        (None, Some(1..)) => (),
        _ => {
            return Err(AppError::validation(
                "Supply 1–500 positive event IDs or a positive throughId",
            ));
        }
    }
    releases::mark(
        &state.db,
        &user.id,
        body.event_ids,
        body.through_id,
        now_millis(),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
