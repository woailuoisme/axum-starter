use crate::configs::{apply_bool, apply_env};
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Validate)]
#[serde(default)]
pub struct AppConfig {
    #[validate(length(min = 1))]
    pub name: String,
    pub env: String,
    pub debug: bool,
    pub key: String,
    #[validate(url)]
    pub url: String,
    #[validate(nested)]
    pub server: ServerConfig,
    pub timezone: String,
    pub datetime_format: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "laxum".to_string(),
            env: "local".to_string(),
            debug: true,
            key: String::new(),
            url: "http://localhost:8000".to_string(),
            server: ServerConfig::default(),
            timezone: "UTC".to_string(),
            datetime_format: "%Y-%m-%dT%H:%M:%S%.6f%:z".to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    #[validate(range(min = 1, max = 65535))]
    pub port: u16,
}

impl AppConfig {
    pub fn apply_env_overrides(&mut self) {
        apply_env(&mut self.name, &["APP_NAME"]);
        apply_env(&mut self.env, &["APP_ENV"]);
        apply_bool(&mut self.debug, &["APP_DEBUG"]);
        apply_env(&mut self.key, &["APP_KEY"]);
        apply_env(&mut self.url, &["APP_URL"]);
        apply_env(&mut self.server.host, &["APP_HOST", "SERVER_HOST", "HOST"]);
        apply_env(&mut self.server.port, &["APP_PORT", "SERVER_PORT", "PORT"]);
        apply_env(&mut self.timezone, &["APP_TIMEZONE", "TIMEZONE"]);
        apply_env(
            &mut self.datetime_format,
            &["APP_DATETIME_FORMAT", "DATETIME_FORMAT"],
        );
    }
}
