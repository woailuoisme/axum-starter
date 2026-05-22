use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct HashingConfig {
    pub driver: String,
    pub argon2: Argon2Config,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Argon2Config {
    pub memory_cost: u32,
    pub time_cost: u32,
    pub parallelism: u32,
}

impl HashingConfig {
    pub const fn apply_env_overrides(&mut self) {
        // No current environment variable overrides for hashing
    }
}
