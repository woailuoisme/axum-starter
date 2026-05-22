use serde::de::DeserializeOwned;
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("configuration key not found: {0}")]
    NotFound(String),
    #[error("failed to deserialize configuration value for key '{key}': {error}")]
    DeserializationFailed { key: String, error: String },
}

pub trait ConfigRepository: Send + Sync {
    /// Get a config value by key (with dot notation, e.g., "app.name") as a dynamic JSON Value.
    fn get(&self, key: &str) -> Option<Value>;

    /// Get a config value and deserialize it into a specific type.
    fn get_as<T: DeserializeOwned>(&self, key: &str) -> Result<T, ConfigError>;

    /// Check if a configuration key exists.
    fn has(&self, key: &str) -> bool;
}
