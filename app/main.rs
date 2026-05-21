use std::net::SocketAddr;
use tracing_subscriber::prelude::*;

use axum_diesel_starter::core::config::config;
use axum_diesel_starter::core::db::{create_pool, run_migrations};
use axum_diesel_starter::core::routes::app_router;
use axum_diesel_starter::core::state::AppState;

#[tokio::main]
async fn main() {
    // Initialize tracing for logging
    init_tracing();

    // Load application configuration
    let app_config = config().await;
    let db_url = app_config.db_url();

    // Create database pool based on the configured URL
    let pool = create_pool(db_url);

    // Run database migrations
    if let Err(err) = run_migrations(&pool).await {
        tracing::error!("Failed to run migrations: {:?}", err);
        return;
    }

    // Create application state and main router
    let state = AppState { pool };
    let app = app_router(state);

    // Get server host and port from configuration
    let host = app_config.server_host();
    let port = app_config.server_port();
    let address = format!("{host}:{port}");
    let socket_addr: SocketAddr = address.parse().expect("Unable to parse socket address");

    // Log the server address and start serving
    tracing::info!("listening on http://{}", socket_addr);

    let listener = tokio::net::TcpListener::bind(socket_addr)
        .await
        .expect("Failed to bind");

    axum::serve(listener, app)
        .await
        .expect("Server failed to run");
}

// Function to initialize tracing
fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "axum_diesel_starter=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}
