//! HTTP request handlers

use axum::Router;

mod chat;
mod health;
mod models;

pub fn routes() -> Router {
    Router::new()
        .merge(health::routes())
        .merge(models::routes())
        .merge(chat::routes())
}