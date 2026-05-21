use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, Version,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HashError {
    #[error("password hashing failed: {0}")]
    Hash(String),
    #[error("invalid password hash: {0}")]
    InvalidHash(String),
}

pub struct Argon2Hasher {
    memory_cost: u32,
    time_cost: u32,
    parallelism: u32,
}

impl Argon2Hasher {
    #[must_use]
    pub fn from_config() -> Self {
        let config = crate::configs::config();
        Self {
            memory_cost: config.hashing.argon2.memory_cost,
            time_cost: config.hashing.argon2.time_cost,
            parallelism: config.hashing.argon2.parallelism,
        }
    }

    fn argon2(&self) -> Result<Argon2<'static>, HashError> {
        let params = Params::new(self.memory_cost, self.time_cost, self.parallelism, None)
            .map_err(|err| HashError::Hash(err.to_string()))?;

        Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
    }
}

impl super::contracts::PasswordHasher for Argon2Hasher {
    fn make(&self, value: &str) -> Result<String, HashError> {
        let salt = SaltString::generate(&mut OsRng);
        self.argon2()?
            .hash_password(value.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|err| HashError::Hash(err.to_string()))
    }

    fn check(&self, value: &str, hashed_value: &str) -> Result<bool, HashError> {
        let parsed_hash = PasswordHash::new(hashed_value)
            .map_err(|err| HashError::InvalidHash(err.to_string()))?;

        Ok(self
            .argon2()?
            .verify_password(value.as_bytes(), &parsed_hash)
            .is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::hash::contracts::PasswordHasher;

    #[test]
    fn hashes_and_verifies_passwords() {
        let hasher = Argon2Hasher {
            memory_cost: 19_456,
            time_cost: 2,
            parallelism: 1,
        };

        let hashed = hasher.make("secret").expect("password hashed");

        assert!(hasher.check("secret", &hashed).expect("password checked"));
        assert!(!hasher.check("wrong", &hashed).expect("password checked"));
    }
}
