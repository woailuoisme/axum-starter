use super::contracts::{HashError, PasswordHasher};
use super::manager::manager;
use std::sync::Arc;

pub struct Hash;

impl Hash {
    /// Hash the given value using the default hasher driver.
    ///
    /// # Errors
    /// Returns `HashError` if driver resolution or hashing fails.
    pub fn make(value: &str) -> Result<String, HashError> {
        manager().default_hasher()?.make(value)
    }

    /// Check the given plain value against the hash.
    ///
    /// # Errors
    /// Returns `HashError` if driver resolution or verification fails.
    pub fn check(value: &str, hashed_value: &str) -> Result<bool, HashError> {
        manager().default_hasher()?.check(value, hashed_value)
    }

    /// Resolve a specific hasher driver by name.
    ///
    /// # Errors
    /// Returns `HashError::UnsupportedDriver` if the driver name is not recognized.
    pub fn driver(name: &str) -> Result<Arc<dyn PasswordHasher + Send + Sync>, HashError> {
        manager().driver(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facade_hashes_and_verifies_with_default_driver() {
        let hashed = Hash::make("facade-secret").expect("password hashed");
        assert!(Hash::check("facade-secret", &hashed).expect("password checked"));
        assert!(!Hash::check("wrong", &hashed).expect("password checked"));
    }

    #[test]
    fn facade_resolves_and_uses_specific_driver() {
        let driver = Hash::driver("argon2").expect("driver resolved");
        let hashed = driver.make("driver-secret").expect("password hashed");
        assert!(driver
            .check("driver-secret", &hashed)
            .expect("password checked"));
    }
}
