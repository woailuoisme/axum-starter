pub mod schema;
pub mod types;

pub use types::CustomUuid;

use crate::core::errors::{internal_error, AppError};
use crate::core::state::DbPool;
use deadpool_diesel::Runtime;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("databases/migrations");

/// Creates the `DbPool` based on the database URL connection protocol.
pub fn create_pool(db_url: &str) -> DbPool {
    if db_url.starts_with("postgres://") || db_url.starts_with("postgresql://") {
        tracing::info!("Connecting to PostgreSQL...");
        let manager = deadpool_diesel::postgres::Manager::new(db_url.to_string(), Runtime::Tokio1);
        let pool = deadpool_diesel::postgres::Pool::builder(manager)
            .build()
            .expect("Failed to create PostgreSQL connection pool");
        DbPool::Postgres(pool)
    } else {
        tracing::info!("Connecting to SQLite...");
        let clean_path = db_url.strip_prefix("sqlite://").unwrap_or(db_url);
        let manager =
            deadpool_diesel::sqlite::Manager::new(clean_path.to_string(), Runtime::Tokio1);
        let pool = deadpool_diesel::sqlite::Pool::builder(manager)
            .build()
            .expect("Failed to create SQLite connection pool");
        DbPool::Sqlite(pool)
    }
}

/// Runs database migrations.
pub async fn run_migrations(pool: &DbPool) -> Result<(), AppError> {
    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(internal_error)?;
            conn.interact(|conn_inner| conn_inner.run_pending_migrations(MIGRATIONS).map(|_| ()))
                .await
                .map_err(internal_error)?
                .map_err(internal_error)?;
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(internal_error)?;
            conn.interact(|conn_inner| conn_inner.run_pending_migrations(MIGRATIONS).map(|_| ()))
                .await
                .map_err(internal_error)?
                .map_err(internal_error)?;
        },
    }
    Ok(())
}
