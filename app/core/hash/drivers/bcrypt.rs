use crate::core::hash::contracts::{HashError, PasswordHasher};

pub struct BcryptHasher {
    /// bcrypt cost factor (4–31). Laravel default is 12.
    cost: u32,
}

impl BcryptHasher {
    #[must_use]
    pub fn from_config() -> Self {
        let config = crate::configs::config();
        Self {
            cost: config.hashing.bcrypt.cost,
        }
    }
}

impl PasswordHasher for BcryptHasher {
    fn make(&self, value: &str) -> Result<String, HashError> {
        bcrypt::hash(value, self.cost).map_err(|e| HashError::Hash(e.to_string()))
    }

    fn check(&self, value: &str, hashed_value: &str) -> Result<bool, HashError> {
        bcrypt::verify(value, hashed_value).map_err(|e| HashError::InvalidHash(e.to_string()))
    }

    /// Returns `true` when the stored hash was produced with a different cost factor
    /// than the current configuration, meaning the password should be rehashed.
    fn needs_rehash(&self, hashed_value: &str) -> bool {
        // bcrypt::HashParts lets us inspect the cost of an existing hash
        match hashed_value.parse::<bcrypt::HashParts>() {
            Ok(parts) => parts.get_cost() != self.cost,
            Err(_) => true, // unparseable hash always needs rehash
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Use cost=4 (minimum) to keep tests fast
    fn hasher() -> BcryptHasher {
        BcryptHasher { cost: 4 }
    }

    #[test]
    fn hashes_and_verifies_password() {
        let h = hasher();
        let hashed = h.make("secret").expect("hashed");
        assert!(h.check("secret", &hashed).expect("checked"));
        assert!(!h.check("wrong", &hashed).expect("checked"));
    }

    #[test]
    fn make_produces_different_hashes_for_same_input() {
        let h = hasher();
        let h1 = h.make("secret").expect("hashed");
        let h2 = h.make("secret").expect("hashed");
        assert_ne!(h1, h2, "bcrypt uses random salt each time");
    }

    #[test]
    fn needs_rehash_returns_false_for_same_cost() {
        let h = hasher();
        let hashed = h.make("secret").expect("hashed");
        assert!(!h.needs_rehash(&hashed), "same cost should not need rehash");
    }

    #[test]
    fn needs_rehash_returns_true_when_cost_changed() {
        let h = hasher(); // cost=4
        let hashed = h.make("secret").expect("hashed");

        let updated = BcryptHasher { cost: 6 };
        assert!(
            updated.needs_rehash(&hashed),
            "higher cost should need rehash"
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

    #[test]
    fn check_returns_error_for_invalid_hash() {
        let h = hasher();
        let result = h.check("password", "not-a-valid-hash");
        assert!(result.is_err());
    }
}
