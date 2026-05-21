use super::contracts::CacheError;
use super::manager::get_store;
use std::time::Duration;

pub struct Cache;

impl Cache {
    pub async fn get(key: &str) -> Result<Option<String>, CacheError> {
        get_store().get(key).await
    }

    pub async fn put(key: &str, value: impl Into<String>, ttl: Duration) -> Result<(), CacheError> {
        get_store().put(key, value.into(), Some(ttl)).await
    }

    pub async fn add(
        key: &str,
        value: impl Into<String>,
        ttl: Duration,
    ) -> Result<bool, CacheError> {
        get_store().add(key, value.into(), Some(ttl)).await
    }

    pub async fn forever(key: &str, value: impl Into<String>) -> Result<(), CacheError> {
        get_store().forever(key, value.into()).await
    }

    pub async fn forget(key: &str) -> Result<(), CacheError> {
        get_store().forget(key).await
    }

    pub async fn flush() -> Result<(), CacheError> {
        get_store().flush().await
    }

    pub async fn has(key: &str) -> Result<bool, CacheError> {
        get_store().has(key).await
    }

    pub async fn pull(key: &str) -> Result<Option<String>, CacheError> {
        get_store().pull(key).await
    }
}
