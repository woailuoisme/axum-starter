use deadpool_diesel::Runtime;
use diesel_migrations::MigrationHarness;
use diesel_migrations::{embed_migrations, EmbeddedMigrations};
use std::net::SocketAddr;
use tracing_subscriber::prelude::*;

// Define modules for different parts of the application
mod config;
mod domain;
mod errors;
mod handlers;
mod infra;
mod routes;
mod state;
mod utils;

// Import necessary items from modules
use crate::config::config;
use crate::errors::{internal_error, AppError};
use crate::routes::app_router;
use crate::state::{AppState, DbPool};

// Embed database migrations
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("databases/migrations");

// Main asynchronous function to start the application
#[tokio::main]
async fn main() {
    // Initialize tracing for logging
    init_tracing();

    // Load application configuration
    let app_config = config().await;
    let db_url = app_config.db_url();

    // Determine the database type from URL and build the appropriate pool
    let pool = if db_url.starts_with("postgres://") || db_url.starts_with("postgresql://") {
        tracing::info!("Connecting to PostgreSQL...");
        let manager = deadpool_diesel::postgres::Manager::new(db_url.to_string(), Runtime::Tokio1);
        let pool = deadpool_diesel::postgres::Pool::builder(manager)
            .build()
            .expect("Failed to create PostgreSQL connection pool");
        DbPool::Postgres(pool)
    } else {
        tracing::info!("Connecting to SQLite...");
        // Strip the sqlite:// prefix if it is present
        let clean_path = if let Some(path) = db_url.strip_prefix("sqlite://") {
            path
        } else {
            db_url
        };
        let manager =
            deadpool_diesel::sqlite::Manager::new(clean_path.to_string(), Runtime::Tokio1);
        let pool = deadpool_diesel::sqlite::Pool::builder(manager)
            .build()
            .expect("Failed to create SQLite connection pool");
        DbPool::Sqlite(pool)
    };

    // Run database migrations
    if let Err(err) = run_migrations(&pool).await {
        tracing::error!("Failed to run migrations: {:?}", err);
        // Consider exiting the application or handling the error appropriately
        return;
    }

    // Create application state containing the connection pool
    let state = AppState { pool };

    // Create the application router with the defined routes
    let app = app_router(state.clone());

    // Get server host and port from configuration
    let host = app_config.server_host();
    let port = app_config.server_port();
    let address = format!("{host}:{port}");
    // Parse the address into a SocketAddr
    let socket_addr: SocketAddr = address.parse().expect("Unable to parse socket address");

    // Log the server address
    tracing::info!("listening on http://{}", socket_addr);

    // Bind the server to the specified address
    let listener = tokio::net::TcpListener::bind(socket_addr)
        .await
        .expect("Failed to bind");

    // Start the axum server
    axum::serve(listener, app)
        .await
        .expect("Server failed to run");
}

// Function to initialize tracing
fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                "example_tokio_postgres=debug,axum_diesel_real_world=debug".into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}

// Asynchronous function to run database migrations
async fn run_migrations(pool: &DbPool) -> Result<(), AppError> {
    match pool {
        DbPool::Postgres(p) => {
            // Get a database connection from the pool
            let conn = p.get().await.map_err(internal_error)?;
            // Run pending migrations on the connection
            conn.interact(|conn_inner| conn_inner.run_pending_migrations(MIGRATIONS).map(|_| ()))
                .await
                .map_err(internal_error)? // Handle potential errors from the interact block
                .map_err(internal_error)?; // Handle potential errors from run_pending_migrations
        },
        DbPool::Sqlite(p) => {
            // Get a database connection from the pool
            let conn = p.get().await.map_err(internal_error)?;
            // Run pending migrations on the connection
            conn.interact(|conn_inner| conn_inner.run_pending_migrations(MIGRATIONS).map(|_| ()))
                .await
                .map_err(internal_error)? // Handle potential errors from the interact block
                .map_err(internal_error)?; // Handle potential errors from run_pending_migrations
        },
    }
    Ok(())
}
