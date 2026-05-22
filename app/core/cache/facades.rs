use super::contracts::{CacheError, CacheStore};
use super::manager::manager;
use std::sync::Arc;
use std::time::Duration;

pub struct Cache;

impl Cache {
    /// Resolve a specific cache store by name
    pub async fn store(name: &str) -> Result<Arc<dyn CacheStore>, CacheError> {
        manager().store(name).await
    }

    pub async fn get(key: &str) -> Result<Option<String>, CacheError> {
        manager().default_store().await?.get(key).await
    }

    pub async fn put(key: &str, value: impl Into<String>, ttl: Duration) -> Result<(), CacheError> {
        manager()
            .default_store()
            .await?
            .put(key, value.into(), Some(ttl))
            .await
    }

    pub async fn add(
        key: &str,
        value: impl Into<String>,
        ttl: Duration,
    ) -> Result<bool, CacheError> {
        manager()
            .default_store()
            .await?
            .add(key, value.into(), Some(ttl))
            .await
    }

    pub async fn forever(key: &str, value: impl Into<String>) -> Result<(), CacheError> {
        manager()
            .default_store()
            .await?
            .forever(key, value.into())
            .await
    }

    pub async fn forget(key: &str) -> Result<(), CacheError> {
        manager().default_store().await?.forget(key).await
    }

    pub async fn flush() -> Result<(), CacheError> {
        manager().default_store().await?.flush().await
    }

    pub async fn has(key: &str) -> Result<bool, CacheError> {
        manager().default_store().await?.has(key).await
    }

    pub async fn pull(key: &str) -> Result<Option<String>, CacheError> {
        manager().default_store().await?.pull(key).await
    }
}
