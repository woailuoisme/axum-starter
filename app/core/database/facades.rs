use super::contracts::Connection;
use super::manager::manager;
use crate::core::exceptions::AppError;
use crate::core::http::state::DbPool;
use std::sync::Arc;

/// A Laravel-style facade delegating calls to the underlying `DatabaseManager`
pub struct Database;

impl Database {
    /// Get the default database connection pool
    #[must_use]
    pub fn connection() -> DbPool {
        manager()
            .connection(None)
            .expect("Failed to resolve default database connection")
            .pool()
            .clone()
    }

    /// Resolve a connection pool by its driver/connection name (e.g., "sqlite", "pgsql")
    pub fn connection_for(name: &str) -> Result<Arc<dyn Connection>, AppError> {
        manager().connection(Some(name))
    }

    /// Run pending database migrations with high availability retries
    pub async fn migrate(pool: &DbPool) -> Result<(), AppError> {
        super::connectors::retry_with_backoff(
            || async { super::connectors::run_migrations(pool).await },
            3,
        )
        .await
    }
}
