//! OpenAI-compatible models endpoint

use axum::{routing::get, Json, Router};
use serde_json::json;

pub fn routes() -> Router {
    Router::new().route("/v1/models", get(list_models))
}

async fn list_models() -> Json<serde_json::Value> {
    Json(json!({
        "object": "list",
        "data": [
            {
                "id": "mcp-default",
                "object": "model",
                "created": 1700000000,
                "owned_by": "mcp-proxy"
            }
        ]
    }))
}