use super::super::contracts::{CacheError, CacheStore};
use async_trait::async_trait;
use redis::AsyncCommands;
use std::time::Duration;

pub struct RedisCacheStore {
    manager: redis::aio::ConnectionManager,
}

impl RedisCacheStore {
    pub async fn new(redis_url: &str) -> Result<Self, CacheError> {
        let client =
            redis::Client::open(redis_url).map_err(|e| CacheError::Driver(e.to_string()))?;
        let manager = client
            .get_connection_manager()
            .await
            .map_err(|e| CacheError::Driver(e.to_string()))?;

        Ok(Self { manager })
    }
}

#[async_trait]
impl CacheStore for RedisCacheStore {
    async fn get(&self, key: &str) -> Result<Option<String>, CacheError> {
        let mut conn = self.manager.clone();
        let val: Option<String> = conn
            .get(key)
            .await
            .map_err(|e| CacheError::Driver(e.to_string()))?;
        Ok(val)
    }

    async fn put(&self, key: &str, value: String, ttl: Option<Duration>) -> Result<(), CacheError> {
        let mut conn = self.manager.clone();
        if let Some(ttl) = ttl {
            let seconds = ttl.as_secs();
            conn.set_ex::<_, _, ()>(key, value, seconds)
                .await
                .map_err(|e| CacheError::Driver(e.to_string()))?;
        } else {
            conn.set::<_, _, ()>(key, value)
                .await
                .map_err(|e| CacheError::Driver(e.to_string()))?;
        }
        Ok(())
    }

    async fn forget(&self, key: &str) -> Result<(), CacheError> {
        let mut conn = self.manager.clone();
        conn.del::<_, ()>(key)
            .await
            .map_err(|e| CacheError::Driver(e.to_string()))?;
        Ok(())
    }

    async fn flush(&self) -> Result<(), CacheError> {
        let mut conn = self.manager.clone();
        redis::cmd("FLUSHDB")
            .query_async::<()>(&mut conn)
            .await
            .map_err(|e| CacheError::Driver(e.to_string()))?;
        Ok(())
    }
}
