use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct HashingConfig {
    pub driver: String,
    #[validate(nested)]
    pub argon2: Argon2Config,
    #[validate(nested)]
    pub bcrypt: BcryptConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct Argon2Config {
    pub memory_cost: u32,
    pub time_cost: u32,
    pub parallelism: u32,
}

/// bcrypt driver configuration — mirrors Laravel's `config/hashing.php` bcrypt section.
#[derive(Clone, Debug, Deserialize, Serialize, Validate)]
#[serde(default)]
pub struct BcryptConfig {
    /// Cost factor (4–31). Laravel default is 12.
    #[validate(range(min = 4, max = 31))]
    pub cost: u32,
}

impl Default for BcryptConfig {
    fn default() -> Self {
        Self { cost: 12 }
    }
}

impl HashingConfig {
    pub const fn apply_env_overrides(&mut self) {
        // No current environment variable overrides for hashing
    }
}
