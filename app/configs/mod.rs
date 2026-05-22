use ::config::{Config as RawConfig, ConfigError, File};
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use std::env;
use std::path::Path;
use std::sync::OnceLock;
use validator::Validate;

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

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct Config {
    #[validate(nested)]
    pub app: AppConfig,
    #[validate(nested)]
    pub auth: AuthConfig,
    #[validate(nested)]
    pub hashing: HashingConfig,
    #[validate(nested)]
    pub database: DatabaseConfig,
    #[validate(nested)]
    pub mail: MailConfig,
    #[validate(nested)]
    pub cache: CacheConfig,
    #[validate(nested)]
    pub queue: QueueConfig,
    #[validate(nested)]
    pub filesystems: FilesystemsConfig,
    #[validate(nested)]
    pub services: ServicesConfig,
    #[validate(nested)]
    pub logging: LoggingConfig,
}

impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        dotenv().ok();
        Self::load_from_dir(Path::new("app/configs"))
    }

    pub fn load_from_dir(path: &Path) -> Result<Self, ConfigError> {
        Self::load_from_dir_options(path, true)
    }

    pub fn load_from_dir_options(path: &Path, apply_env: bool) -> Result<Self, ConfigError> {
        let mut builder = RawConfig::builder();
        for file in CONFIG_FILES {
            builder = builder.add_source(File::from(path.join(format!("{file}.toml"))));
        }

        let mut config: Self = builder.build()?.try_deserialize()?;
        if apply_env {
            config.apply_env_overrides();
        }

        // 1. Validate fields using validator crate
        config
            .validate()
            .map_err(|e| ConfigError::Message(format!("Configuration validation failed:\n{e}")))?;

        // 2. Validate custom cross-field rules
        config.validate_custom_rules()?;

        Ok(config)
    }

    fn validate_custom_rules(&self) -> Result<(), ConfigError> {
        // 1. Database driver checking
        let conn = self.database.connection.as_str();
        match conn {
            "sqlite" => {
                if self.database.url.is_empty() && self.database.sqlite.database.trim().is_empty() {
                    return Err(ConfigError::Message(
                        "SQLite database file cannot be empty when connection is 'sqlite'".into(),
                    ));
                }
            },
            "pgsql" | "postgres" | "postgresql" => {
                if self.database.url.is_empty() {
                    if self.database.pgsql.host.trim().is_empty() {
                        return Err(ConfigError::Message(
                            "Postgres host cannot be empty when connection is 'pgsql'".into(),
                        ));
                    }
                    if self.database.pgsql.database.trim().is_empty() {
                        return Err(ConfigError::Message(
                            "Postgres database cannot be empty when connection is 'pgsql'".into(),
                        ));
                    }
                }
            },
            _ => {
                return Err(ConfigError::Message(format!(
                    "Unsupported database connection driver: '{conn}'"
                )));
            },
        }

        // 2. Production environment checks
        if self.app.env == "production" {
            if self.app.debug {
                return Err(ConfigError::Message(
                    "APP_DEBUG must be false when APP_ENV is 'production'".into(),
                ));
            }
            let jwt_sec = self.jwt_secret();
            if jwt_sec.len() < 32 {
                return Err(ConfigError::Message(
                    format!("JWT/APP secret key must be at least 32 characters in production, but is only {} characters long", jwt_sec.len())
                ));
            }
        }

        Ok(())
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
pub(crate) fn apply_env<T>(target: &mut T, keys: &[&str])
where
    T: std::str::FromStr,
{
    if let Some(value) = env_value(keys).and_then(|value| value.parse::<T>().ok()) {
        *target = value;
    }
}

pub(crate) fn apply_bool(target: &mut bool, keys: &[&str]) {
    if let Some(value) = env_value(keys).and_then(|value| parse_bool(&value)) {
        *target = value;
    }
}

pub(crate) fn apply_option<T>(target: &mut Option<T>, keys: &[&str])
where
    T: std::str::FromStr,
{
    if let Some(value) = env_value(keys) {
        let trimmed = value.trim();
        if trimmed.eq_ignore_ascii_case("null") {
            *target = None;
        } else if let Ok(parsed) = trimmed.parse::<T>() {
            *target = Some(parsed);
        }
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
        let config =
            Config::load_from_dir_options(Path::new("app/configs"), false).expect("config loads");

        assert_eq!(config.server_host(), "127.0.0.1");
        assert_eq!(config.server_port(), 8000);
        assert_eq!(config.db_url(), "sqlite://db.sqlite");
        assert!(!config.jwt_secret().is_empty());
        assert!(config.mail_username().is_none());
        assert!(config.mail_password().is_none());
    }

    #[test]
    fn builds_pgsql_url_without_password() {
        let mut config =
            Config::load_from_dir_options(Path::new("app/configs"), false).expect("config loads");
        config.database.connection = "pgsql".to_string();
        config.database.pgsql.database = "laxum".to_string();

        assert_eq!(config.db_url(), "postgres://postgres@127.0.0.1:5432/laxum");
    }

    #[test]
    fn loads_from_custom_directory() {
        let temp_dir = temp_config_dir();
        copy_config_files(&temp_dir);

        let config = Config::load_from_dir_options(&temp_dir, false).expect("config loads");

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

    #[test]
    fn invalid_server_port_fails_validation() {
        let temp_dir = temp_config_dir();
        copy_config_files(&temp_dir);

        // Modify port to 0 (out of 1..=65535)
        let app_toml_path = temp_dir.join("app.toml");
        let app_toml_content = fs::read_to_string(&app_toml_path).unwrap();
        let app_toml_content = app_toml_content.replace("port = 8000", "port = 0");
        fs::write(&app_toml_path, app_toml_content).unwrap();

        let result = Config::load_from_dir_options(&temp_dir, false);
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Configuration validation failed"));
        assert!(err_msg.contains("port"));

        fs::remove_dir_all(temp_dir).unwrap();
    }

    #[test]
    fn invalid_url_fails_validation() {
        let temp_dir = temp_config_dir();
        copy_config_files(&temp_dir);

        // Modify url to an invalid URL format
        let app_toml_path = temp_dir.join("app.toml");
        let app_toml_content = fs::read_to_string(&app_toml_path).unwrap();
        let app_toml_content =
            app_toml_content.replace("url = \"http://localhost:8000\"", "url = \"invalid-url\"");
        fs::write(&app_toml_path, app_toml_content).unwrap();

        let result = Config::load_from_dir_options(&temp_dir, false);
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Configuration validation failed"));
        assert!(err_msg.contains("url"));

        fs::remove_dir_all(temp_dir).unwrap();
    }

    #[test]
    fn pgsql_missing_host_fails_custom_validation() {
        let temp_dir = temp_config_dir();
        copy_config_files(&temp_dir);

        // Change connection to pgsql, host to empty
        let db_toml_path = temp_dir.join("database.toml");
        let db_toml_content = fs::read_to_string(&db_toml_path).unwrap();
        let db_toml_content = db_toml_content
            .replace("connection = \"sqlite\"", "connection = \"pgsql\"")
            .replace("[database.pgsql]", "[database.pgsql]\nhost = \"\"");
        fs::write(&db_toml_path, db_toml_content).unwrap();

        let result = Config::load_from_dir_options(&temp_dir, false);
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Postgres host cannot be empty when connection is 'pgsql'"));

        fs::remove_dir_all(temp_dir).unwrap();
    }

    #[test]
    fn production_mode_checks() {
        let temp_dir = temp_config_dir();
        copy_config_files(&temp_dir);

        // In production env, debug cannot be true
        let app_toml_path = temp_dir.join("app.toml");
        let app_toml_content = fs::read_to_string(&app_toml_path).unwrap();
        let app_toml_content = app_toml_content.replace("env = \"local\"", "env = \"production\"");
        fs::write(&app_toml_path, app_toml_content).unwrap();

        let result = Config::load_from_dir_options(&temp_dir, false);
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("APP_DEBUG must be false when APP_ENV is 'production'"));

        // In production env, debug false but key too short
        let app_toml_content = fs::read_to_string(&app_toml_path).unwrap();
        let app_toml_content = app_toml_content.replace("debug = true", "debug = false");
        fs::write(&app_toml_path, app_toml_content).unwrap();

        let result = Config::load_from_dir_options(&temp_dir, false);
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("JWT/APP secret key must be at least 32 characters in production"));

        fs::remove_dir_all(temp_dir).unwrap();
    }

    #[test]
    fn invalid_mail_from_address_fails_validation() {
        let temp_dir = temp_config_dir();
        copy_config_files(&temp_dir);

        let mail_toml_path = temp_dir.join("mail.toml");
        let mail_toml_content = fs::read_to_string(&mail_toml_path).unwrap();
        let mail_toml_content = mail_toml_content.replace(
            "from_address = \"noreply@example.com\"",
            "from_address = \"invalid-email\"",
        );
        fs::write(&mail_toml_path, mail_toml_content).unwrap();

        let result = Config::load_from_dir_options(&temp_dir, false);
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Configuration validation failed"));
        assert!(err_msg.contains("from_address"));

        fs::remove_dir_all(temp_dir).unwrap();
    }

    #[test]
    fn test_env_overrides() {
        let temp_dir = temp_config_dir();
        copy_config_files(&temp_dir);

        // We temporarily set some environment variables
        env::set_var("APP_NAME", "override-app-name");
        env::set_var("APP_PORT", "9999");

        let config = Config::load_from_dir_options(&temp_dir, true).expect("config loads");

        assert_eq!(config.app.name, "override-app-name");
        assert_eq!(config.app.server.port, 9999);

        // Clean up environment variables
        env::remove_var("APP_NAME");
        env::remove_var("APP_PORT");

        fs::remove_dir_all(temp_dir).unwrap();
    }
}
