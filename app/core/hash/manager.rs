use super::contracts::{HashError, PasswordHasher};
use super::drivers::Argon2Hasher;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub static HASH_MANAGER: OnceLock<HashManager> = OnceLock::new();

pub struct HashManager {
    drivers: Mutex<HashMap<String, Arc<dyn PasswordHasher + Send + Sync>>>,
}

impl HashManager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            drivers: Mutex::new(HashMap::new()),
        }
    }

    /// Resolve a specific hasher driver by name
    ///
    /// # Errors
    /// Returns `HashError::UnsupportedDriver` if the driver name is not recognized.
    pub fn driver(&self, name: &str) -> Result<Arc<dyn PasswordHasher + Send + Sync>, HashError> {
        // Safe because the mutex is locked immediately and unlocked when it goes out of scope
        let mut drivers = self.drivers.lock().unwrap();
        if let Some(driver) = drivers.get(name) {
            return Ok(Arc::clone(driver));
        }

        let driver: Arc<dyn PasswordHasher + Send + Sync> = match name {
            "argon2" => Arc::new(Argon2Hasher::from_config()),
            _ => return Err(HashError::UnsupportedDriver(name.to_string())),
        };

        drivers.insert(name.to_string(), Arc::clone(&driver));
        drop(drivers);
        Ok(driver)
    }

    /// Resolve the default hasher driver from the configuration
    ///
    /// # Errors
    /// Returns `HashError::UnsupportedDriver` if the driver configured is not recognized.
    pub fn default_hasher(&self) -> Result<Arc<dyn PasswordHasher + Send + Sync>, HashError> {
        let config = crate::configs::config();
        self.driver(&config.hashing.driver)
    }
}

impl Default for HashManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Global helper to get the `HashManager` instance
#[must_use]
pub fn manager() -> &'static HashManager {
    HASH_MANAGER.get_or_init(HashManager::new)
}
