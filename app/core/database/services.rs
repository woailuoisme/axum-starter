use crate::core::exceptions::AppError;
use crate::core::http::state::DbPool;

pub struct ConfiguredDatabase {
    url: String,
}

impl ConfiguredDatabase {
    #[must_use]
    pub fn from_config() -> Self {
        Self {
            url: crate::configs::config().db_url(),
        }
    }
}

impl super::contracts::DatabaseManager for ConfiguredDatabase {
    fn connection(&self) -> DbPool {
        crate::core::database::connection::create_pool(&self.url)
    }

    async fn migrate(&self, pool: &DbPool) -> Result<(), AppError> {
        crate::core::database::connection::run_migrations(pool).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::database::contracts::DatabaseManager;

    #[test]
    fn creates_configured_database_service() {
        let database = ConfiguredDatabase {
            url: "sqlite://db.sqlite".to_string(),
        };

        assert!(matches!(database.connection(), DbPool::Sqlite(_)));
    }
}
