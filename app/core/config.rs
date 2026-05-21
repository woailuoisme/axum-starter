use std::env;

use dotenvy::dotenv;
use tokio::sync::OnceCell;

#[derive(Debug)]
struct ServerConfig {
    host: String,
    port: u16,
}

#[derive(Debug)]
struct DatabaseConfig {
    url: String,
}

#[derive(Debug)]
pub struct Config {
    server: ServerConfig,
    db: DatabaseConfig,
}

impl Config {
    #[must_use]
    pub fn db_url(&self) -> &str {
        &self.db.url
    }

    #[must_use]
    pub fn server_host(&self) -> &str {
        &self.server.host
    }

    #[must_use]
    pub const fn server_port(&self) -> u16 {
        self.server.port
    }
}

pub static CONFIG: OnceCell<Config> = OnceCell::const_new();

async fn init_config() -> Config {
    dotenv().ok();
    let host = env::var("APP_HOST")
        .or_else(|_| env::var("SERVER_HOST"))
        .or_else(|_| env::var("HOST"))
        .unwrap_or_else(|_| String::from("127.0.0.1"));

    let port = env::var("APP_PORT")
        .or_else(|_| env::var("SERVER_PORT"))
        .or_else(|_| env::var("PORT"))
        .unwrap_or_else(|_| String::from("8000"))
        .parse::<u16>()
        .unwrap_or(8000);

    let server_config = ServerConfig { host, port };

    let db_url = if let Ok(conn) = env::var("DB_CONNECTION") {
        if conn == "sqlite" {
            let db_name = env::var("DB_DATABASE").unwrap_or_else(|_| "db.sqlite".to_string());
            format!("sqlite://{db_name}")
        } else if conn == "pgsql" || conn == "postgres" {
            let host = env::var("DB_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
            let port = env::var("DB_PORT").unwrap_or_else(|_| "5432".to_string());
            let database = env::var("DB_DATABASE").unwrap_or_else(|_| "postgres".to_string());
            let username = env::var("DB_USERNAME").unwrap_or_else(|_| "postgres".to_string());
            let password = env::var("DB_PASSWORD").unwrap_or_default();

            if password.is_empty() {
                format!("postgres://{username}@{host}:{port}/{database}")
            } else {
                format!("postgres://{username}:{password}@{host}:{port}/{database}")
            }
        } else {
            env::var("DATABASE_URL").unwrap_or_else(|_| String::from("sqlite://db.sqlite"))
        }
    } else {
        env::var("DATABASE_URL").unwrap_or_else(|_| String::from("sqlite://db.sqlite"))
    };

    let database_config = DatabaseConfig { url: db_url };

    Config {
        server: server_config,
        db: database_config,
    }
}

pub async fn config() -> &'static Config {
    CONFIG.get_or_init(init_config).await
}
