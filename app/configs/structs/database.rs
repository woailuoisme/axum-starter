use crate::configs::{apply_env, apply_option};
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Validate)]
#[serde(default)]
pub struct DatabaseConfig {
    pub connection: String,
    pub url: String,
    #[validate(nested)]
    pub sqlite: SqliteConfig,
    #[validate(nested)]
    pub pgsql: PgsqlConfig,
    #[validate(nested)]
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

#[derive(Clone, Debug, Deserialize, Serialize, Validate)]
#[serde(default)]
pub struct PoolConfig {
    pub max_size: usize,
    pub wait_timeout: Option<u64>,
    pub create_timeout: Option<u64>,
    pub recycle_timeout: Option<u64>,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self {
            max_size: 10,
            wait_timeout: Some(30),
            create_timeout: Some(30),
            recycle_timeout: Some(30),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Validate)]
#[serde(default)]
pub struct SqliteConfig {
    pub database: String,
    #[validate(nested)]
    pub pool: PoolConfig,
}

impl Default for SqliteConfig {
    fn default() -> Self {
        Self {
            database: "db.sqlite".to_string(),
            pool: PoolConfig::default(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Validate)]
#[serde(default)]
pub struct PgsqlConfig {
    pub host: String,
    #[validate(range(min = 1, max = 65535))]
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    #[validate(nested)]
    pub pool: PoolConfig,
}

impl Default for PgsqlConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 5432,
            database: "postgres".to_string(),
            username: "postgres".to_string(),
            password: String::new(),
            pool: PoolConfig::default(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, Validate)]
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

impl DatabaseConfig {
    pub fn apply_env_overrides(&mut self) {
        apply_env(&mut self.url, &["DATABASE_URL"]);
        apply_env(&mut self.connection, &["DB_CONNECTION"]);
        apply_env(&mut self.sqlite.database, &["DB_DATABASE"]);
        apply_env(&mut self.pgsql.host, &["DB_HOST"]);
        apply_env(&mut self.pgsql.port, &["DB_PORT"]);
        apply_env(&mut self.pgsql.database, &["DB_DATABASE"]);
        apply_env(&mut self.pgsql.username, &["DB_USERNAME"]);
        apply_env(&mut self.pgsql.password, &["DB_PASSWORD"]);

        apply_env(
            &mut self.sqlite.pool.max_size,
            &["DB_SQLITE_POOL_MAX_SIZE", "DB_POOL_MAX_SIZE"],
        );
        apply_option(
            &mut self.sqlite.pool.wait_timeout,
            &["DB_SQLITE_POOL_WAIT_TIMEOUT", "DB_POOL_WAIT_TIMEOUT"],
        );
        apply_option(
            &mut self.sqlite.pool.create_timeout,
            &["DB_SQLITE_POOL_CREATE_TIMEOUT", "DB_POOL_CREATE_TIMEOUT"],
        );
        apply_option(
            &mut self.sqlite.pool.recycle_timeout,
            &["DB_SQLITE_POOL_RECYCLE_TIMEOUT", "DB_POOL_RECYCLE_TIMEOUT"],
        );

        apply_env(
            &mut self.pgsql.pool.max_size,
            &["DB_PGSQL_POOL_MAX_SIZE", "DB_POOL_MAX_SIZE"],
        );
        apply_option(
            &mut self.pgsql.pool.wait_timeout,
            &["DB_PGSQL_POOL_WAIT_TIMEOUT", "DB_POOL_WAIT_TIMEOUT"],
        );
        apply_option(
            &mut self.pgsql.pool.create_timeout,
            &["DB_PGSQL_POOL_CREATE_TIMEOUT", "DB_POOL_CREATE_TIMEOUT"],
        );
        apply_option(
            &mut self.pgsql.pool.recycle_timeout,
            &["DB_PGSQL_POOL_RECYCLE_TIMEOUT", "DB_POOL_RECYCLE_TIMEOUT"],
        );

        apply_env(&mut self.redis.default, &["REDIS_URL", "REDIS_DEFAULT_URL"]);
        apply_env(&mut self.redis.cache, &["REDIS_CACHE_URL"]);
    }
}
