use super::contracts::PasswordHasher;
use super::services::{Argon2Hasher, HashError};

pub struct Hash;

impl Hash {
    pub fn make(value: &str) -> Result<String, HashError> {
        Argon2Hasher::from_config().make(value)
    }

    pub fn check(value: &str, hashed_value: &str) -> Result<bool, HashError> {
        Argon2Hasher::from_config().check(value, hashed_value)
    }
}
