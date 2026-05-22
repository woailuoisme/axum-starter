use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct AppConfig {
    pub name: String,
    pub env: String,
    pub debug: bool,
    pub key: String,
    pub url: String,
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

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl AppConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.name, &["APP_NAME"]);
        super::super::apply_string(&mut self.env, &["APP_ENV"]);
        super::super::apply_bool(&mut self.debug, &["APP_DEBUG"]);
        super::super::apply_string(&mut self.key, &["APP_KEY"]);
        super::super::apply_string(&mut self.url, &["APP_URL"]);
        super::super::apply_string(&mut self.server.host, &["APP_HOST", "SERVER_HOST", "HOST"]);
        super::super::apply_u16(&mut self.server.port, &["APP_PORT", "SERVER_PORT", "PORT"]);
        super::super::apply_string(&mut self.timezone, &["APP_TIMEZONE", "TIMEZONE"]);
        super::super::apply_string(
            &mut self.datetime_format,
            &["APP_DATETIME_FORMAT", "DATETIME_FORMAT"],
        );
    }
}
