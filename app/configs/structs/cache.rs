use crate::configs::apply_env;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct CacheConfig {
    pub default: String,
    pub prefix: String,
    #[validate(nested)]
    pub stores: CacheStoresConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct CacheStoresConfig {
    #[validate(nested)]
    pub array: CacheStoreConfig,
    #[validate(nested)]
    pub redis: RedisCacheStoreConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct CacheStoreConfig {
    pub driver: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct RedisCacheStoreConfig {
    pub driver: String,
    pub connection: String,
}

impl CacheConfig {
    pub fn apply_env_overrides(&mut self) {
        apply_env(&mut self.default, &["CACHE_STORE", "CACHE_DRIVER"]);
        apply_env(&mut self.prefix, &["CACHE_PREFIX"]);
    }
}
