use crate::configs::apply_env;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct AuthConfig {
    pub guard: String,
    pub password_reset_expire_minutes: u32,
    #[validate(nested)]
    pub jwt: JwtConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct JwtConfig {
    pub secret: String,
    pub ttl_minutes: u32,
    pub refresh_ttl_minutes: u32,
    pub algorithm: String,
}

impl AuthConfig {
    pub fn apply_env_overrides(&mut self) {
        apply_env(&mut self.jwt.secret, &["JWT_SECRET"]);
        apply_env(&mut self.jwt.ttl_minutes, &["JWT_TTL", "JWT_TTL_MINUTES"]);
        apply_env(
            &mut self.jwt.refresh_ttl_minutes,
            &["JWT_REFRESH_TTL", "JWT_REFRESH_TTL_MINUTES"],
        );
    }
}
