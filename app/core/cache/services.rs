use super::manager::manager;
use crate::core::exceptions::AppError;

/// `CacheServiceProvider` initializes and validates cache configuration on boot
pub struct CacheServiceProvider;

impl CacheServiceProvider {
    /// Boot the cache services and verify health of the default connection/store
    pub async fn boot() -> Result<(), AppError> {
        // Resolve default store on boot to fail-fast if configuration/driver is invalid
        if let Err(e) = manager().default_store().await {
            return Err(crate::core::exceptions::internal_error(format!(
                "Failed to initialize default cache store: {e:?}"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_service_provider_boots() {
        let res = CacheServiceProvider::boot().await;
        assert!(res.is_ok());
    }
}
