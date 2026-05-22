use super::contracts::{HashError, HashManagerContract, PasswordHasher};
use super::manager::manager;
use std::sync::Arc;

/// Static facade for the hashing system — mirrors Laravel's `Hash` facade.
///
/// # Examples
/// ```rust,ignore
/// let hashed = Hash::make("secret")?;
/// assert!(Hash::check("secret", &hashed)?);
///
/// if Hash::needs_rehash(&hashed) {
///     let new_hash = Hash::make("secret")?;
///     // persist new_hash to database
/// }
/// ```
pub struct Hash;

impl Hash {
    /// Hash the given value using the default hasher driver.
    ///
    /// # Errors
    /// Returns `HashError` if driver resolution or hashing fails.
    pub fn make(value: &str) -> Result<String, HashError> {
        manager().default_hasher()?.make(value)
    }

    /// Check the given plain value against the hash.
    ///
    /// # Errors
    /// Returns `HashError` if driver resolution or verification fails.
    pub fn check(value: &str, hashed_value: &str) -> Result<bool, HashError> {
        manager().default_hasher()?.check(value, hashed_value)
    }

    /// Determine if the given hash needs to be rehashed based on the current config.
    ///
    /// Returns `true` when cost parameters have changed since the hash was created,
    /// indicating the password should be rehashed on the user's next successful login.
    ///
    /// # Errors
    /// Returns `HashError` if driver resolution fails.
    pub fn needs_rehash(hashed_value: &str) -> Result<bool, HashError> {
        Ok(manager().default_hasher()?.needs_rehash(hashed_value))
    }

    /// Resolve a specific hasher driver by name.
    ///
    /// # Errors
    /// Returns `HashError::UnsupportedDriver` if the driver name is not recognized.
    pub fn driver(name: &str) -> Result<Arc<dyn PasswordHasher + Send + Sync>, HashError> {
        manager().driver(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── make / check ──────────────────────────────────────────────────────────

    #[test]
    fn make_returns_non_empty_hash() {
        let hashed = Hash::make("secret").expect("hashed");
        assert!(!hashed.is_empty());
    }

    #[test]
    fn make_produces_different_hashes_for_same_input() {
        // Argon2 uses a random salt each time
        let h1 = Hash::make("secret").expect("hashed");
        let h2 = Hash::make("secret").expect("hashed");
        assert_ne!(h1, h2, "each hash should use a unique salt");
    }

    #[test]
    fn check_returns_true_for_correct_password() {
        let hashed = Hash::make("correct-password").expect("hashed");
        assert!(Hash::check("correct-password", &hashed).expect("checked"));
    }

    #[test]
    fn check_returns_false_for_wrong_password() {
        let hashed = Hash::make("correct-password").expect("hashed");
        assert!(!Hash::check("wrong-password", &hashed).expect("checked"));
    }

    #[test]
    fn check_returns_error_for_invalid_hash() {
        let result = Hash::check("password", "not-a-valid-hash");
        assert!(result.is_err(), "invalid hash should return error");
    }

    // ── needs_rehash ──────────────────────────────────────────────────────────

    #[test]
    fn needs_rehash_returns_false_for_current_config_hash() {
        let hashed = Hash::make("secret").expect("hashed");
        let rehash = Hash::needs_rehash(&hashed).expect("needs_rehash checked");
        assert!(!rehash, "freshly created hash should not need rehash");
    }

    #[test]
    fn needs_rehash_returns_true_for_invalid_hash() {
        let rehash = Hash::needs_rehash("invalid-hash-string").expect("needs_rehash checked");
        assert!(rehash, "invalid hash should always need rehash");
    }

    // ── driver ────────────────────────────────────────────────────────────────

    #[test]
    fn driver_resolves_argon2() {
        let driver = Hash::driver("argon2").expect("driver resolved");
        let hashed = driver.make("driver-secret").expect("hashed");
        assert!(driver.check("driver-secret", &hashed).expect("checked"));
    }

    #[test]
    fn driver_resolves_bcrypt() {
        let driver = Hash::driver("bcrypt").expect("bcrypt driver resolved");
        let hashed = driver.make("bcrypt-secret").expect("hashed");
        assert!(driver.check("bcrypt-secret", &hashed).expect("checked"));
        assert!(!driver.check("wrong", &hashed).expect("checked"));
    }

    #[test]
    fn driver_returns_error_for_unknown_driver() {
        let result = Hash::driver("sha256");
        assert!(matches!(result, Err(HashError::UnsupportedDriver(_))));
    }

    #[test]
    fn driver_supports_needs_rehash() {
        let driver = Hash::driver("argon2").expect("driver resolved");
        let hashed = driver.make("secret").expect("hashed");
        assert!(
            !driver.needs_rehash(&hashed),
            "fresh hash should not need rehash"
        );
    }

    // ── full workflow ─────────────────────────────────────────────────────────

    #[test]
    fn full_hash_check_rehash_workflow() {
        // 1. Hash on registration
        let hashed = Hash::make("user-password").expect("hashed");

        // 2. Verify on login
        assert!(Hash::check("user-password", &hashed).expect("checked"));

        // 3. Check if rehash needed (should be false with current config)
        let needs = Hash::needs_rehash(&hashed).expect("needs_rehash");
        assert!(!needs);
    }
}
