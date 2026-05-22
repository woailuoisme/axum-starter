use ::config::{Config as RawConfig, ConfigError, File};
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use std::env;
use std::path::Path;
use std::sync::OnceLock;

pub mod structs;

// Re-export configurations for convenience
pub use structs::app::AppConfig;
pub use structs::auth::AuthConfig;
pub use structs::cache::CacheConfig;
pub use structs::database::DatabaseConfig;
pub use structs::filesystems::FilesystemsConfig;
pub use structs::hashing::HashingConfig;
pub use structs::logging::LoggingConfig;
pub use structs::mail::MailConfig;
pub use structs::queue::QueueConfig;
pub use structs::services::ServicesConfig;

const CONFIG_FILES: &[&str] = &[
    "app",
    "auth",
    "hashing",
    "database",
    "mail",
    "cache",
    "queue",
    "filesystems",
    "services",
    "logging",
];

static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Config {
    pub app: AppConfig,
    pub auth: AuthConfig,
    pub hashing: HashingConfig,
    pub database: DatabaseConfig,
    pub mail: MailConfig,
    pub cache: CacheConfig,
    pub queue: QueueConfig,
    pub filesystems: FilesystemsConfig,
    pub services: ServicesConfig,
    pub logging: LoggingConfig,
}

impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        dotenv().ok();
        Self::load_from_dir(Path::new("app/configs"))
    }

    pub fn load_from_dir(path: &Path) -> Result<Self, ConfigError> {
        let mut builder = RawConfig::builder();
        for file in CONFIG_FILES {
            builder = builder.add_source(File::from(path.join(format!("{file}.toml"))));
        }

        let mut config: Self = builder.build()?.try_deserialize()?;
        config.apply_env_overrides();
        Ok(config)
    }

    #[must_use]
    pub fn db_url(&self) -> String {
        if !self.database.url.is_empty() {
            return self.database.url.clone();
        }

        match self.database.connection.as_str() {
            "sqlite" => {
                let database = self.database.sqlite.database.trim();
                let database = if database.is_empty() {
                    "db.sqlite"
                } else {
                    database
                };
                format!("sqlite://{database}")
            },
            "pgsql" | "postgres" | "postgresql" => self.pgsql_url(),
            _ => String::from("sqlite://db.sqlite"),
        }
    }

    #[must_use]
    pub fn server_host(&self) -> &str {
        &self.app.server.host
    }

    #[must_use]
    pub const fn server_port(&self) -> u16 {
        self.app.server.port
    }

    #[must_use]
    pub const fn app_debug(&self) -> bool {
        self.app.debug
    }

    #[must_use]
    pub fn jwt_secret(&self) -> &str {
        if !self.auth.jwt.secret.is_empty() {
            &self.auth.jwt.secret
        } else if !self.app.key.is_empty() {
            &self.app.key
        } else {
            "secret"
        }
    }

    #[must_use]
    pub fn mail_username(&self) -> Option<&str> {
        nullable_str(&self.mail.username)
    }

    #[must_use]
    pub fn mail_password(&self) -> Option<&str> {
        nullable_str(&self.mail.password)
    }

    fn pgsql_url(&self) -> String {
        let pgsql = &self.database.pgsql;
        if pgsql.password.is_empty() {
            format!(
                "postgres://{}@{}:{}/{}",
                pgsql.username, pgsql.host, pgsql.port, pgsql.database
            )
        } else {
            format!(
                "postgres://{}:{}@{}:{}/{}",
                pgsql.username, pgsql.password, pgsql.host, pgsql.port, pgsql.database
            )
        }
    }

    fn apply_env_overrides(&mut self) {
        self.app.apply_env_overrides();
        self.auth.apply_env_overrides();
        self.hashing.apply_env_overrides();
        self.database.apply_env_overrides();
        self.mail.apply_env_overrides();
        self.cache.apply_env_overrides();
        self.queue.apply_env_overrides();
        self.filesystems.apply_env_overrides();
        self.services.apply_env_overrides();
        self.logging.apply_env_overrides();
    }
}

pub fn config() -> &'static Config {
    CONFIG.get_or_init(|| Config::load().expect("Failed to load application configuration"))
}

// Env helper functions
pub(crate) fn apply_string(target: &mut String, keys: &[&str]) {
    if let Some(value) = env_value(keys) {
        *target = value;
    }
}

pub(crate) fn apply_bool(target: &mut bool, keys: &[&str]) {
    if let Some(value) = env_value(keys).and_then(|value| parse_bool(&value)) {
        *target = value;
    }
}

pub(crate) fn apply_u16(target: &mut u16, keys: &[&str]) {
    if let Some(value) = env_value(keys).and_then(|value| value.parse::<u16>().ok()) {
        *target = value;
    }
}

pub(crate) fn apply_u32(target: &mut u32, keys: &[&str]) {
    if let Some(value) = env_value(keys).and_then(|value| value.parse::<u32>().ok()) {
        *target = value;
    }
}

fn env_value(keys: &[&str]) -> Option<String> {
    keys.iter()
        .filter_map(|key| env::var(key).ok())
        .find(|value| !value.is_empty())
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

fn nullable_str(value: &str) -> Option<&str> {
    let value = value.trim();
    if value.is_empty() || value.eq_ignore_ascii_case("null") {
        None
    } else {
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn loads_default_config_files() {
        let config = Config::load_from_dir(Path::new("app/configs")).expect("config loads");

        assert_eq!(config.server_host(), "127.0.0.1");
        assert_eq!(config.server_port(), 8000);
        assert_eq!(config.db_url(), "sqlite://db.sqlite");
        assert!(!config.jwt_secret().is_empty());
        assert!(config.mail_username().is_none());
        assert!(config.mail_password().is_none());
    }

    #[test]
    fn builds_pgsql_url_without_password() {
        let mut config = Config::load_from_dir(Path::new("app/configs")).expect("config loads");
        config.database.connection = "pgsql".to_string();
        config.database.pgsql.database = "laxum".to_string();

        assert_eq!(config.db_url(), "postgres://postgres@127.0.0.1:5432/laxum");
    }

    #[test]
    fn loads_from_custom_directory() {
        let temp_dir = temp_config_dir();
        copy_config_files(&temp_dir);

        let config = Config::load_from_dir(&temp_dir).expect("config loads");

        assert_eq!(config.cache.default, "array");
        assert_eq!(config.queue.default, "sync");
        assert_eq!(config.filesystems.default, "local");

        fs::remove_dir_all(temp_dir).expect("temp config dir removed");
    }

    fn temp_config_dir() -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time after unix epoch")
            .as_nanos();
        let path = env::temp_dir().join(format!("laxum-config-test-{suffix}"));
        fs::create_dir_all(&path).expect("temp config dir created");
        path
    }

    fn copy_config_files(target: &Path) {
        for file in CONFIG_FILES {
            let source = Path::new("app/configs").join(format!("{file}.toml"));
            let destination = target.join(format!("{file}.toml"));
            fs::copy(source, destination).expect("config file copied");
        }
    }
}
