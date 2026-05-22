use thiserror::Error;

#[derive(Debug, Error)]
pub enum HashError {
    #[error("password hashing failed: {0}")]
    Hash(String),
    #[error("invalid password hash: {0}")]
    InvalidHash(String),
    #[error("unsupported hashing driver: {0}")]
    UnsupportedDriver(String),
}

/// Core hasher contract — mirrors Laravel's `Illuminate\Contracts\Hashing\Hasher`.
pub trait PasswordHasher {
    /// Hash the given plain-text value.
    fn make(&self, value: &str) -> Result<String, HashError>;

    /// Check the given plain value against the provided hash.
    fn check(&self, value: &str, hashed_value: &str) -> Result<bool, HashError>;

    /// Determine if the given hash has been hashed using the current config options.
    /// Returns `true` when the hash should be rehashed (e.g. cost parameters changed).
    fn needs_rehash(&self, hashed_value: &str) -> bool;
}

/// Hash manager contract — mirrors Laravel's `HashManager` public surface.
pub trait HashManagerContract {
    /// Resolve a specific hasher driver by name.
    ///
    /// # Errors
    /// Returns [`HashError::UnsupportedDriver`] if the driver is not recognized.
    fn driver(
        &self,
        name: &str,
    ) -> Result<std::sync::Arc<dyn PasswordHasher + Send + Sync>, HashError>;

    /// Resolve the default hasher configured in `hashing.toml`.
    ///
    /// # Errors
    /// Returns [`HashError::UnsupportedDriver`] if the configured driver is not recognized.
    fn default_hasher(&self)
        -> Result<std::sync::Arc<dyn PasswordHasher + Send + Sync>, HashError>;
}
