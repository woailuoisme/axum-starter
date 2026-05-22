use serde::{Deserialize, Serialize};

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

impl DatabaseConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.url, &["DATABASE_URL"]);
        super::super::apply_string(&mut self.connection, &["DB_CONNECTION"]);
        super::super::apply_string(&mut self.sqlite.database, &["DB_DATABASE"]);
        super::super::apply_string(&mut self.pgsql.host, &["DB_HOST"]);
        super::super::apply_u16(&mut self.pgsql.port, &["DB_PORT"]);
        super::super::apply_string(&mut self.pgsql.database, &["DB_DATABASE"]);
        super::super::apply_string(&mut self.pgsql.username, &["DB_USERNAME"]);
        super::super::apply_string(&mut self.pgsql.password, &["DB_PASSWORD"]);

        super::super::apply_string(&mut self.redis.default, &["REDIS_URL", "REDIS_DEFAULT_URL"]);
        super::super::apply_string(&mut self.redis.cache, &["REDIS_CACHE_URL"]);
    }
}
