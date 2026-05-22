use crate::core::database::contracts::Connection;
use crate::core::exceptions::AppError;
use crate::core::http::state::DbPool;

pub struct PostgresConnection {
    pool: DbPool,
}

impl PostgresConnection {
    #[must_use]
    pub fn new(url: &str) -> Self {
        Self {
            pool: super::connection::create_pool(url),
        }
    }
}

#[async_trait::async_trait]
impl Connection for PostgresConnection {
    fn pool(&self) -> &DbPool {
        &self.pool
    }

    async fn migrate(&self) -> Result<(), AppError> {
        super::connection::retry_with_backoff(
            || async { super::connection::run_migrations(&self.pool).await },
            3,
        )
        .await
    }

    async fn ping(&self) -> Result<(), AppError> {
        super::connection::retry_with_backoff(
            || async { super::connection::ping(&self.pool).await },
            3,
        )
        .await
    }
}
