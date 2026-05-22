use crate::core::database::contracts::Connection;
use crate::core::exceptions::{internal_error, AppError};
use crate::core::http::state::DbPool;
use deadpool_diesel::Runtime;
use diesel_migrations::MigrationHarness;

pub struct PostgresConnection {
    pool: DbPool,
}

impl PostgresConnection {
    #[must_use]
    pub fn new(url: &str) -> Self {
        let manager = deadpool_diesel::postgres::Manager::new(url.to_string(), Runtime::Tokio1);
        let pool = deadpool_diesel::postgres::Pool::builder(manager)
            .build()
            .expect("Failed to create PostgreSQL connection pool");
        Self {
            pool: DbPool::Postgres(pool),
        }
    }
}

#[async_trait::async_trait]
impl Connection for PostgresConnection {
    fn pool(&self) -> &DbPool {
        &self.pool
    }

    async fn migrate(&self) -> Result<(), AppError> {
        let DbPool::Postgres(pool) = &self.pool else {
            return Err(internal_error("Invalid pool type for PostgresConnection"));
        };
        super::connection::retry_with_backoff(
            || async {
                let conn = pool.get().await.map_err(internal_error)?;
                conn.interact(|conn_inner| {
                    conn_inner
                        .run_pending_migrations(super::connection::MIGRATIONS)
                        .map(|_| ())
                })
                .await
                .map_err(internal_error)?
                .map_err(internal_error)?;
                Ok(())
            },
            3,
        )
        .await
    }

    async fn ping(&self) -> Result<(), AppError> {
        let DbPool::Postgres(pool) = &self.pool else {
            return Err(internal_error("Invalid pool type for PostgresConnection"));
        };
        super::connection::retry_with_backoff(
            || async {
                let conn = pool.get().await.map_err(internal_error)?;
                conn.interact(|conn_inner| {
                    use diesel::prelude::*;
                    diesel::select(diesel::dsl::sql::<diesel::sql_types::Integer>("1"))
                        .get_result::<i32>(conn_inner)
                        .map(|_| ())
                })
                .await
                .map_err(internal_error)?
                .map_err(internal_error)?;
                Ok(())
            },
            3,
        )
        .await
    }
}
