use crate::core::hash::contracts::{HashError, PasswordHasher};
use argon2::{
    password_hash::{
        rand_core::OsRng, PasswordHash, PasswordHasher as Argon2PasswordHasher, PasswordVerifier,
        SaltString,
    },
    Algorithm, Argon2, Params, Version,
};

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

impl PasswordHasher for Argon2Hasher {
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

    /// Returns `true` when the stored hash was produced with different cost parameters
    /// than the current configuration, meaning the password should be rehashed on next login.
    fn needs_rehash(&self, hashed_value: &str) -> bool {
        let Ok(parsed) = PasswordHash::new(hashed_value) else {
            // Unparseable hash always needs rehash
            return true;
        };

        // Extract params from the stored hash and compare with current config
        let Ok(params) = Params::try_from(&parsed) else {
            return true;
        };

        params.m_cost() != self.memory_cost
            || params.t_cost() != self.time_cost
            || params.p_cost() != self.parallelism
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hasher() -> Argon2Hasher {
        Argon2Hasher {
            memory_cost: 19_456,
            time_cost: 2,
            parallelism: 1,
        }
    }

    #[test]
    fn hashes_and_verifies_passwords() {
        let h = hasher();
        let hashed = h.make("secret").expect("password hashed");
        assert!(h.check("secret", &hashed).expect("password checked"));
        assert!(!h.check("wrong", &hashed).expect("password checked"));
    }

    #[test]
    fn needs_rehash_returns_false_for_same_params() {
        let h = hasher();
        let hashed = h.make("secret").expect("password hashed");
        assert!(
            !h.needs_rehash(&hashed),
            "same params should not need rehash"
        );
    }

    #[test]
    fn needs_rehash_returns_true_when_memory_cost_changed() {
        let h = hasher();
        let hashed = h.make("secret").expect("password hashed");

        // Simulate config change: higher memory cost
        let updated = Argon2Hasher {
            memory_cost: 65_536,
            time_cost: 2,
            parallelism: 1,
        };
        assert!(
            updated.needs_rehash(&hashed),
            "changed memory cost should need rehash"
        );
    }

    #[test]
    fn needs_rehash_returns_true_when_time_cost_changed() {
        let h = hasher();
        let hashed = h.make("secret").expect("password hashed");

        let updated = Argon2Hasher {
            memory_cost: 19_456,
            time_cost: 4,
            parallelism: 1,
        };
        assert!(
            updated.needs_rehash(&hashed),
            "changed time cost should need rehash"
        );
    }

    #[test]
    fn needs_rehash_returns_true_for_invalid_hash() {
        let h = hasher();
        assert!(
            h.needs_rehash("not-a-valid-hash"),
            "invalid hash should need rehash"
        );
    }
}
