use laravel::prelude::*;
use serde_json::json;

use crate::rules::{self, Rule};

pub async fn index() -> Json<serde_json::Value> {
    let all = rules::all();
    Json(json!({ "count": all.len(), "data": all }))
}

pub async fn show(Params(id): Params<String>) -> Result<Json<Rule>, Response> {
    match rules::find(&id) {
        Some(rule) => Ok(Json(rule.clone())),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "rule not found", "id": id })),
        )
            .into_response()),
    }
}

pub async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "rules": rules::all().len() }))
}
