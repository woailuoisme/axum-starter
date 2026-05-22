use super::contracts::{ConfigError, ConfigRepository};
use crate::configs::Config as RawConfig;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::OnceLock;

pub struct Repository {
    raw_config: &'static RawConfig,
    serialized: OnceLock<Value>,
}

impl Repository {
    #[must_use]
    pub const fn new(raw_config: &'static RawConfig) -> Self {
        Self {
            raw_config,
            serialized: OnceLock::new(),
        }
    }

    fn get_json(&self) -> &Value {
        self.serialized.get_or_init(|| {
            serde_json::to_value(self.raw_config)
                .expect("Failed to serialize application configuration")
        })
    }
}

impl ConfigRepository for Repository {
    fn get(&self, key: &str) -> Option<Value> {
        let mut current = self.get_json();
        for part in key.split('.') {
            if part.is_empty() {
                continue;
            }
            match current {
                Value::Object(map) => {
                    current = map.get(part)?;
                },
                Value::Array(arr) => {
                    let index = part.parse::<usize>().ok()?;
                    current = arr.get(index)?;
                },
                _ => return None,
            }
        }
        Some(current.clone())
    }

    fn get_as<T: DeserializeOwned>(&self, key: &str) -> Result<T, ConfigError> {
        let val = self
            .get(key)
            .ok_or_else(|| ConfigError::NotFound(key.to_string()))?;
        serde_json::from_value(val).map_err(|e| ConfigError::DeserializationFailed {
            key: key.to_string(),
            error: e.to_string(),
        })
    }

    fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
}

static REPOSITORY: OnceLock<Repository> = OnceLock::new();

#[must_use]
pub fn repository() -> &'static Repository {
    REPOSITORY.get_or_init(|| Repository::new(crate::configs::config()))
}
