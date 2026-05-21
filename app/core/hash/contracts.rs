use super::services::HashError;

pub trait PasswordHasher {
    fn make(&self, value: &str) -> Result<String, HashError>;
    fn check(&self, value: &str, hashed_value: &str) -> Result<bool, HashError>;
}
