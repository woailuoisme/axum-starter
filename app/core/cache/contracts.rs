use async_trait::async_trait;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CacheError {
    #[error("cache store lock failed")]
    Lock,
    #[error("cache driver error: {0}")]
    Driver(String),
}

#[async_trait]
pub trait CacheStore: Send + Sync {
    /// Retrieve an item from the cache by key.
    async fn get(&self, key: &str) -> Result<Option<String>, CacheError>;

    /// Store an item in the cache for a given number of seconds.
    async fn put(&self, key: &str, value: String, ttl: Option<Duration>) -> Result<(), CacheError>;

    /// Store an item in the cache if the key does not exist.
    async fn add(
        &self,
        key: &str,
        value: String,
        ttl: Option<Duration>,
    ) -> Result<bool, CacheError> {
        if self.has(key).await? {
            Ok(false)
        } else {
            self.put(key, value, ttl).await?;
            Ok(true)
        }
    }

    /// Store an item in the cache indefinitely.
    async fn forever(&self, key: &str, value: String) -> Result<(), CacheError> {
        self.put(key, value, None).await
    }

    /// Determine if an item exists in the cache.
    async fn has(&self, key: &str) -> Result<bool, CacheError> {
        self.get(key).await.map(|value| value.is_some())
    }

    /// Retrieve an item from the cache and delete it.
    async fn pull(&self, key: &str) -> Result<Option<String>, CacheError> {
        let value = self.get(key).await?;
        if value.is_some() {
            self.forget(key).await?;
        }
        Ok(value)
    }

    /// Remove an item from the cache.
    async fn forget(&self, key: &str) -> Result<(), CacheError>;

    /// Remove all items from the cache.
    async fn flush(&self) -> Result<(), CacheError>;
}
