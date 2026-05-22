use ::config::{Config as RawConfig, ConfigError, File};
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use std::env;
use std::path::Path;
use std::sync::OnceLock;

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

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct AppConfig {
    pub name: String,
    pub env: String,
    pub debug: bool,
    pub key: String,
    pub url: String,
    pub server: ServerConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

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

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct HashingConfig {
    pub driver: String,
    pub argon2: Argon2Config,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct Argon2Config {
    pub memory_cost: u32,
    pub time_cost: u32,
    pub parallelism: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct DatabaseConfig {
    pub connection: String,
    pub url: String,
    pub sqlite: SqliteConfig,
    pub pgsql: PgsqlConfig,
    pub redis: DatabaseRedisConfig,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            connection: "sqlite".to_string(),
            url: String::new(),
            sqlite: SqliteConfig::default(),
            pgsql: PgsqlConfig::default(),
            redis: DatabaseRedisConfig::default(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct SqliteConfig {
    pub database: String,
}

impl Default for SqliteConfig {
    fn default() -> Self {
        Self {
            database: "db.sqlite".to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct PgsqlConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
}

impl Default for PgsqlConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 5432,
            database: "postgres".to_string(),
            username: "postgres".to_string(),
            password: String::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct DatabaseRedisConfig {
    pub default: String,
    pub cache: String,
}

impl Default for DatabaseRedisConfig {
    fn default() -> Self {
        Self {
            default: "redis://127.0.0.1:6379/0".to_string(),
            cache: "redis://127.0.0.1:6379/1".to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct MailConfig {
    pub mailer: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub encryption: String,
    pub from_address: String,
    pub from_name: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct CacheConfig {
    pub default: String,
    pub prefix: String,
    pub stores: CacheStoresConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct CacheStoresConfig {
    pub array: CacheStoreConfig,
    pub redis: RedisCacheStoreConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct CacheStoreConfig {
    pub driver: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct RedisCacheStoreConfig {
    pub driver: String,
    pub connection: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct QueueConfig {
    pub default: String,
    pub connections: QueueConnectionsConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct QueueConnectionsConfig {
    pub sync: QueueConnectionConfig,
    pub redis: RedisQueueConnectionConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct QueueConnectionConfig {
    pub driver: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct RedisQueueConnectionConfig {
    pub driver: String,
    pub connection: String,
    pub queue: String,
    pub retry_after: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct FilesystemsConfig {
    pub default: String,
    pub disks: FilesystemDisksConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct FilesystemDisksConfig {
    pub local: LocalDiskConfig,
    pub public: PublicDiskConfig,
    pub s3: S3DiskConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct LocalDiskConfig {
    pub driver: String,
    pub root: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct PublicDiskConfig {
    pub driver: String,
    pub root: String,
    pub url: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct S3DiskConfig {
    pub driver: String,
    pub key: String,
    pub secret: String,
    pub region: String,
    pub bucket: String,
    pub endpoint: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct ServicesConfig {
    pub resend: ResendServiceConfig,
    pub s3: S3ServiceConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct ResendServiceConfig {
    pub key: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct S3ServiceConfig {
    pub endpoint: String,
    pub region: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct LoggingConfig {
    pub default: String,
    pub level: String,
    pub channels: LoggingChannelsConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct LoggingChannelsConfig {
    pub stack: StackLogChannelConfig,
    pub stderr: LogChannelConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct StackLogChannelConfig {
    pub driver: String,
    pub channels: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct LogChannelConfig {
    pub driver: String,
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
        apply_string(&mut self.app.name, &["APP_NAME"]);
        apply_string(&mut self.app.env, &["APP_ENV"]);
        apply_bool(&mut self.app.debug, &["APP_DEBUG"]);
        apply_string(&mut self.app.key, &["APP_KEY"]);
        apply_string(&mut self.app.url, &["APP_URL"]);
        apply_string(
            &mut self.app.server.host,
            &["APP_HOST", "SERVER_HOST", "HOST"],
        );
        apply_u16(
            &mut self.app.server.port,
            &["APP_PORT", "SERVER_PORT", "PORT"],
        );

        apply_string(&mut self.auth.jwt.secret, &["JWT_SECRET"]);
        apply_u32(
            &mut self.auth.jwt.ttl_minutes,
            &["JWT_TTL", "JWT_TTL_MINUTES"],
        );
        apply_u32(
            &mut self.auth.jwt.refresh_ttl_minutes,
            &["JWT_REFRESH_TTL", "JWT_REFRESH_TTL_MINUTES"],
        );

        apply_string(&mut self.database.url, &["DATABASE_URL"]);
        apply_string(&mut self.database.connection, &["DB_CONNECTION"]);
        apply_string(&mut self.database.sqlite.database, &["DB_DATABASE"]);
        apply_string(&mut self.database.pgsql.host, &["DB_HOST"]);
        apply_u16(&mut self.database.pgsql.port, &["DB_PORT"]);
        apply_string(&mut self.database.pgsql.database, &["DB_DATABASE"]);
        apply_string(&mut self.database.pgsql.username, &["DB_USERNAME"]);
        apply_string(&mut self.database.pgsql.password, &["DB_PASSWORD"]);

        apply_string(
            &mut self.database.redis.default,
            &["REDIS_URL", "REDIS_DEFAULT_URL"],
        );
        apply_string(&mut self.database.redis.cache, &["REDIS_CACHE_URL"]);

        apply_string(&mut self.mail.mailer, &["MAIL_MAILER"]);
        apply_string(&mut self.mail.host, &["MAIL_HOST", "SMTP_HOST"]);
        apply_u16(&mut self.mail.port, &["MAIL_PORT", "SMTP_PORT"]);
        apply_string(&mut self.mail.username, &["MAIL_USERNAME", "SMTP_USERNAME"]);
        apply_string(&mut self.mail.password, &["MAIL_PASSWORD", "SMTP_PASSWORD"]);
        apply_string(&mut self.mail.encryption, &["MAIL_ENCRYPTION"]);
        apply_string(
            &mut self.mail.from_address,
            &["MAIL_FROM_ADDRESS", "MAIL_FROM"],
        );
        apply_string(&mut self.mail.from_name, &["MAIL_FROM_NAME"]);

        apply_string(&mut self.cache.default, &["CACHE_STORE", "CACHE_DRIVER"]);
        apply_string(&mut self.cache.prefix, &["CACHE_PREFIX"]);

        apply_string(&mut self.queue.default, &["QUEUE_CONNECTION"]);
        apply_string(&mut self.queue.connections.redis.queue, &["REDIS_QUEUE"]);
        apply_u32(
            &mut self.queue.connections.redis.retry_after,
            &["QUEUE_RETRY_AFTER"],
        );

        apply_string(&mut self.filesystems.default, &["FILESYSTEM_DISK"]);
        apply_string(&mut self.filesystems.disks.s3.key, &["AWS_ACCESS_KEY_ID"]);
        apply_string(
            &mut self.filesystems.disks.s3.secret,
            &["AWS_SECRET_ACCESS_KEY"],
        );
        apply_string(
            &mut self.filesystems.disks.s3.region,
            &["AWS_DEFAULT_REGION"],
        );
        apply_string(&mut self.filesystems.disks.s3.bucket, &["AWS_BUCKET"]);
        apply_string(&mut self.filesystems.disks.s3.endpoint, &["AWS_ENDPOINT"]);

        apply_string(&mut self.services.resend.key, &["RESEND_API_KEY"]);
        apply_string(&mut self.services.s3.endpoint, &["AWS_ENDPOINT"]);
        apply_string(&mut self.services.s3.region, &["AWS_DEFAULT_REGION"]);

        apply_string(&mut self.logging.level, &["LOG_LEVEL", "RUST_LOG"]);
    }
}

pub fn config() -> &'static Config {
    CONFIG.get_or_init(|| Config::load().expect("Failed to load application configuration"))
}

fn apply_string(target: &mut String, keys: &[&str]) {
    if let Some(value) = env_value(keys) {
        *target = value;
    }
}

fn apply_bool(target: &mut bool, keys: &[&str]) {
    if let Some(value) = env_value(keys).and_then(|value| parse_bool(&value)) {
        *target = value;
    }
}

fn apply_u16(target: &mut u16, keys: &[&str]) {
    if let Some(value) = env_value(keys).and_then(|value| value.parse::<u16>().ok()) {
        *target = value;
    }
}

fn apply_u32(target: &mut u32, keys: &[&str]) {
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
        assert_eq!(config.jwt_secret(), "secret");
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
