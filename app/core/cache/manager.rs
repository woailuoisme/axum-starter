use super::contracts::{CacheError, CacheStore};
use super::drivers::array::ArrayCacheStore;
use super::drivers::null::NullCacheStore;
use super::drivers::redis::RedisCacheStore;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub struct CacheManager {
    stores: Mutex<HashMap<String, Arc<dyn CacheStore>>>,
}

impl CacheManager {
    /// Create a new `CacheManager` instance
    #[must_use]
    pub fn new() -> Self {
        Self {
            stores: Mutex::new(HashMap::new()),
        }
    }

    /// Resolve a specific cache store by name
    pub async fn store(&self, name: &str) -> Result<Arc<dyn CacheStore>, CacheError> {
        self.resolve(Some(name)).await
    }

    /// Resolve the default cache store
    pub async fn default_store(&self) -> Result<Arc<dyn CacheStore>, CacheError> {
        self.resolve(None).await
    }

    /// Helper to resolve a store
    async fn resolve(&self, name: Option<&str>) -> Result<Arc<dyn CacheStore>, CacheError> {
        let store_name = name.unwrap_or_else(|| crate::configs::config().cache.default.as_str());

        {
            let stores = self.stores.lock().map_err(|_| CacheError::Lock)?;

            if let Some(store) = stores.get(store_name) {
                return Ok(Arc::clone(store));
            }
        }

        // Create new cache store outside the lock to avoid deadlocks or blocking during async init
        let store: Arc<dyn CacheStore> = match store_name {
            "array" => Arc::new(ArrayCacheStore::new()),
            "null" => Arc::new(NullCacheStore),
            "redis" => {
                let config = crate::configs::config();
                let connection = &config.cache.stores.redis.connection;
                let redis_url = match connection.as_str() {
                    "cache" => &config.database.redis.cache,
                    _ => &config.database.redis.default,
                };
                Arc::new(RedisCacheStore::new(redis_url).await?)
            },
            other => {
                return Err(CacheError::Driver(format!(
                    "Unsupported cache store/driver: {other}"
                )))
            },
        };

        let mut stores = self.stores.lock().map_err(|_| CacheError::Lock)?;

        // Double-check store in case another thread initialized it
        if let Some(existing) = stores.get(store_name) {
            return Ok(Arc::clone(existing));
        }

        stores.insert(store_name.to_string(), Arc::clone(&store));
        drop(stores);
        Ok(store)
    }
}

impl Default for CacheManager {
    fn default() -> Self {
        Self::new()
    }
}

static CACHE_MANAGER: OnceLock<CacheManager> = OnceLock::new();

/// Global cache manager accessor
#[must_use]
pub fn manager() -> &'static CacheManager {
    CACHE_MANAGER.get_or_init(CacheManager::new)
}
