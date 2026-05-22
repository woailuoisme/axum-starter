use super::contracts::{HashError, HashManagerContract, PasswordHasher};
use super::drivers::{Argon2Hasher, BcryptHasher};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub static HASH_MANAGER: OnceLock<HashManager> = OnceLock::new();

#[derive(Default)]
pub struct HashManager {
    drivers: Mutex<HashMap<String, Arc<dyn PasswordHasher + Send + Sync>>>,
}

impl std::fmt::Debug for HashManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let drivers = self.drivers.lock().unwrap();
        f.debug_struct("HashManager")
            .field("drivers", &drivers.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl HashManager {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl HashManagerContract for HashManager {
    /// Resolve a specific hasher driver by name.
    ///
    /// # Errors
    /// Returns `HashError::UnsupportedDriver` if the driver name is not recognized.
    fn driver(&self, name: &str) -> Result<Arc<dyn PasswordHasher + Send + Sync>, HashError> {
        let mut drivers = self.drivers.lock().unwrap();
        if let Some(driver) = drivers.get(name) {
            return Ok(Arc::clone(driver));
        }

        let driver: Arc<dyn PasswordHasher + Send + Sync> = match name {
            "argon2" => Arc::new(Argon2Hasher::from_config()),
            "bcrypt" => Arc::new(BcryptHasher::from_config()),
            _ => return Err(HashError::UnsupportedDriver(name.to_string())),
        };

        drivers.insert(name.to_string(), Arc::clone(&driver));
        drop(drivers);
        Ok(driver)
    }

    /// Resolve the default hasher driver from the configuration.
    ///
    /// # Errors
    /// Returns `HashError::UnsupportedDriver` if the configured driver is not recognized.
    fn default_hasher(&self) -> Result<Arc<dyn PasswordHasher + Send + Sync>, HashError> {
        let config = crate::configs::config();
        self.driver(&config.hashing.driver)
    }
}

/// Global helper to get the `HashManager` instance.
#[must_use]
pub fn manager() -> &'static HashManager {
    HASH_MANAGER.get_or_init(HashManager::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_manager() {
        let mgr = HashManager::new();
        let _ = mgr;
    }

    #[test]
    fn resolves_argon2_driver() {
        let mgr = HashManager::new();
        let driver = mgr.driver("argon2").expect("argon2 driver resolved");
        let hashed = driver.make("test").expect("hashed");
        assert!(driver.check("test", &hashed).expect("checked"));
    }

    #[test]
    fn resolves_bcrypt_driver() {
        let mgr = HashManager::new();
        let driver = mgr.driver("bcrypt").expect("bcrypt driver resolved");
        let hashed = driver.make("test").expect("hashed");
        assert!(driver.check("test", &hashed).expect("checked"));
    }

    #[test]
    fn returns_error_for_unknown_driver() {
        let mgr = HashManager::new();
        let result = mgr.driver("sha256");
        assert!(matches!(result, Err(HashError::UnsupportedDriver(_))));
    }

    #[test]
    fn caches_driver_instance() {
        let mgr = HashManager::new();
        let d1 = mgr.driver("argon2").expect("first resolve");
        let d2 = mgr.driver("argon2").expect("second resolve");
        assert!(Arc::ptr_eq(&d1, &d2));
    }

    #[test]
    fn caches_bcrypt_driver_instance() {
        let mgr = HashManager::new();
        let d1 = mgr.driver("bcrypt").expect("first resolve");
        let d2 = mgr.driver("bcrypt").expect("second resolve");
        assert!(Arc::ptr_eq(&d1, &d2));
    }

    #[test]
    fn resolves_default_hasher() {
        let mgr = manager();
        let hasher = mgr.default_hasher().expect("default hasher resolved");
        let hashed = hasher.make("default-test").expect("hashed");
        assert!(hasher.check("default-test", &hashed).expect("checked"));
    }
}
