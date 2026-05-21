use super::super::contracts::{CacheError, CacheStore};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct CacheEntry {
    value: String,
    expires_at: Option<Instant>,
}

impl CacheEntry {
    fn is_expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| Instant::now() >= expires_at)
    }
}

pub struct ArrayCacheStore {
    store: Mutex<HashMap<String, CacheEntry>>,
}

impl ArrayCacheStore {
    #[must_use]
    pub fn new() -> Self {
        Self {
            store: Mutex::new(HashMap::new()),
        }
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
        let mut store = self.store.lock().map_err(|_| CacheError::Lock)?;
        let Some(entry) = store.get(key).cloned() else {
            return Ok(None);
        };

        if entry.is_expired() {
            store.remove(key);
            drop(store);
            Ok(None)
        } else {
            Ok(Some(entry.value))
        }
    }

    async fn put(&self, key: &str, value: String, ttl: Option<Duration>) -> Result<(), CacheError> {
        let expires_at = ttl.map(|t| Instant::now() + t);
        let entry = CacheEntry { value, expires_at };

        self.store
            .lock()
            .map_err(|_| CacheError::Lock)?
            .insert(key.to_string(), entry);
        Ok(())
    }

    async fn forget(&self, key: &str) -> Result<(), CacheError> {
        self.store.lock().map_err(|_| CacheError::Lock)?.remove(key);
        Ok(())
    }

    async fn flush(&self) -> Result<(), CacheError> {
        self.store.lock().map_err(|_| CacheError::Lock)?.clear();
        Ok(())
    }
}
