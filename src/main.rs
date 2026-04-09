//! MCP Stealth Proxy - A transparent proxy for MCP protocol

mod handlers;
mod mcp;
mod proxy;
mod utils;

use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::utils::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = Config::from_env()?;

    tracing::info!("Starting MCP Stealth Proxy on {}", config.bind_address());

    // Build router
    let app = Router::new()
        .merge(handlers::routes())
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any));

    // Start server
    let listener = tokio::net::TcpListener::bind(config.bind_address()).await?;
    axum::serve(listener, app).await?;

    Ok(())
}