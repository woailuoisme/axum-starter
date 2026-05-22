use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct AuthConfig {
    pub guard: String,
    pub password_reset_expire_minutes: u32,
    pub jwt: JwtConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct JwtConfig {
    pub secret: String,
    pub ttl_minutes: u32,
    pub refresh_ttl_minutes: u32,
    pub algorithm: String,
}

impl AuthConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.jwt.secret, &["JWT_SECRET"]);
        super::super::apply_u32(&mut self.jwt.ttl_minutes, &["JWT_TTL", "JWT_TTL_MINUTES"]);
        super::super::apply_u32(
            &mut self.jwt.refresh_ttl_minutes,
            &["JWT_REFRESH_TTL", "JWT_REFRESH_TTL_MINUTES"],
        );
    }
}
