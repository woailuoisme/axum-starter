use crate::core::exceptions::AppError;
use crate::core::http::state::DbPool;

#[async_trait::async_trait]
pub trait Connection: Send + Sync {
    /// Get the underlying database pool
    fn pool(&self) -> &DbPool;

    /// Run migrations on this connection
    async fn migrate(&self) -> Result<(), AppError>;

    /// Check health / ping the connection (High Availability)
    async fn ping(&self) -> Result<(), AppError>;
}
