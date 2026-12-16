use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub fn normalize(mut model: Value) -> Value {
    let mut payload = json!({});
    for key in [
        "name",
        "provider",
        "family",
        "country",
        "releaseDate",
        "contextWindowTokens",
        "reasoningSupport",
        "weightAvailability",
        "minPool",
    ] {
        payload[key] = model[key].take();
    }
    payload["minPool"] = json!(payload["minPool"].as_i64().unwrap_or(0).clamp(0, 2));
    for key in [
        "categories",
        "aliases",
        "inputModalities",
        "outputModalities",
        "useCases",
    ] {
        let values: std::collections::BTreeSet<_> = model[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        payload[key] = json!(values);
    }
    if let Some(details) = model["categoryDetails"].as_object() {
        for (category, properties) in details {
            for (field, value) in properties.as_object().into_iter().flatten() {
                let mut value = value.clone();
                if let Some(items) = value.as_array_mut() {
                    items.sort_by_cached_key(Value::to_string);
                    items.dedup();
                }
                payload[format!("categoryDetails.{category}.{field}")] = value;
            }
        }
    }
    payload
}

pub fn fingerprint(payload: &Value) -> String {
    format!("{:x}", Sha256::digest(payload.to_string()))
}

pub fn changed_fields<'a>(old: &'a Value, new: &'a Value) -> std::collections::BTreeSet<&'a str> {
    [old, new]
        .into_iter()
        .filter_map(Value::as_object)
        .flat_map(|m| m.keys())
        .filter(|k| old[*k] != new[*k])
        .map(String::as_str)
        .collect()
}

#[cfg(test)]
mod tests;
