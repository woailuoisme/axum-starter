use super::contracts::DatabaseManager;
use super::services::ConfiguredDatabase;
use crate::core::exceptions::AppError;
use crate::core::http::state::DbPool;

pub struct Database;

impl Database {
    #[must_use]
    pub fn connection() -> DbPool {
        ConfiguredDatabase::from_config().connection()
    }

    pub async fn migrate(pool: &DbPool) -> Result<(), AppError> {
        ConfiguredDatabase::from_config().migrate(pool).await
    }
}
