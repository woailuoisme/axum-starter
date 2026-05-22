use super::contracts::{ConfigError, ConfigRepository};
use super::repository::repository;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub struct Config;

impl Config {
    /// Get a configuration value by key with dot notation (e.g., `Config::get("app.name")`).
    #[must_use]
    pub fn get(key: &str) -> Option<Value> {
        repository().get(key)
    }

    /// Get a configuration value or return a default.
    #[must_use]
    pub fn get_or(key: &str, default: Value) -> Value {
        repository().get(key).unwrap_or(default)
    }

    /// Get a configuration value and deserialize it into a specific type.
    ///
    /// # Errors
    /// Returns `ConfigError` if the key is not found or deserialization fails.
    pub fn get_as<T: DeserializeOwned>(key: &str) -> Result<T, ConfigError> {
        repository().get_as(key)
    }

    /// Check if a configuration key exists.
    #[must_use]
    pub fn has(key: &str) -> bool {
        repository().has(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_config_facade_dot_notation() {
        // Test basic get
        let app_name = Config::get("app.name");
        assert!(app_name.is_some());
        assert_eq!(app_name.unwrap(), json!(crate::configs::config().app.name));

        // Test get_as with strong typing
        let port: u16 = Config::get_as("app.server.port").expect("port exists");
        assert_eq!(port, crate::configs::config().app.server.port);

        let debug: bool = Config::get_as("app.debug").expect("debug exists");
        assert_eq!(debug, crate::configs::config().app.debug);

        // Test non-existent keys
        assert!(Config::get("invalid.key").is_none());
        assert!(Config::get_as::<String>("invalid.key").is_err());

        // Test has
        assert!(Config::has("database.connection"));
        assert!(!Config::has("database.invalid_field"));
    }
}
