use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct CacheConfig {
    pub default: String,
    pub prefix: String,
    pub stores: CacheStoresConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct CacheStoresConfig {
    pub array: CacheStoreConfig,
    pub redis: RedisCacheStoreConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct CacheStoreConfig {
    pub driver: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct RedisCacheStoreConfig {
    pub driver: String,
    pub connection: String,
}

impl CacheConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.default, &["CACHE_STORE", "CACHE_DRIVER"]);
        super::super::apply_string(&mut self.prefix, &["CACHE_PREFIX"]);
    }
}
