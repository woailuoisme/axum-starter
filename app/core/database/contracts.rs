use crate::core::exceptions::AppError;
use crate::core::http::state::DbPool;
use std::future::Future;

pub trait DatabaseManager {
    fn connection(&self) -> DbPool;
    fn migrate(&self, pool: &DbPool) -> impl Future<Output = Result<(), AppError>> + Send;
}
