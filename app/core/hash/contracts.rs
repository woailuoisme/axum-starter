use thiserror::Error;

#[derive(Debug, Error)]
pub enum HashError {
    #[error("password hashing failed: {0}")]
    Hash(String),
    #[error("invalid password hash: {0}")]
    InvalidHash(String),
    #[error("unsupported hashing driver: {0}")]
    UnsupportedDriver(String),
}

pub trait PasswordHasher {
    fn make(&self, value: &str) -> Result<String, HashError>;
    fn check(&self, value: &str, hashed_value: &str) -> Result<bool, HashError>;
}
