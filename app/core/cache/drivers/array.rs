use super::super::contracts::{CacheError, CacheStore};
use async_trait::async_trait;
use moka::future::Cache;
use moka::policy::Expiry;
use std::time::Duration;

#[derive(Clone)]
pub struct MokaEntry {
    pub value: String,
    pub ttl: Option<Duration>,
}

struct CacheExpiry;

impl Expiry<String, MokaEntry> for CacheExpiry {
    fn expire_after_create(
        &self,
        _key: &String,
        value: &MokaEntry,
        _current_time: std::time::Instant,
    ) -> Option<Duration> {
        // If no TTL is provided, keep the entry for a long time (100 years)
        value.ttl.or(Some(Duration::from_hours(876_000)))
    }
}

pub struct ArrayCacheStore {
    cache: Cache<String, MokaEntry>,
}

impl ArrayCacheStore {
    #[must_use]
    pub fn new() -> Self {
        let cache = Cache::builder().expire_after(CacheExpiry).build();
        Self { cache }
    }
}

impl Default for ArrayCacheStore {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl CacheStore for ArrayCacheStore {
    async fn get(&self, key: &str) -> Result<Option<String>, CacheError> {
        Ok(self.cache.get(key).await.map(|entry| entry.value))
    }

    async fn put(&self, key: &str, value: String, ttl: Option<Duration>) -> Result<(), CacheError> {
        let entry = MokaEntry { value, ttl };
        self.cache.insert(key.to_string(), entry).await;
        Ok(())
    }

    async fn forget(&self, key: &str) -> Result<(), CacheError> {
        self.cache.invalidate(key).await;
        Ok(())
    }

    async fn flush(&self) -> Result<(), CacheError> {
        self.cache.invalidate_all();
        Ok(())
    }
}
