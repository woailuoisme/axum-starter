use super::connectors::{PostgresConnection, SqliteConnection};
use super::contracts::Connection;
use crate::core::exceptions::{internal_error, AppError};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Database manager for resolving and caching database connections
pub struct DatabaseManager {
    connections: Mutex<HashMap<String, Arc<dyn Connection>>>,
}

impl DatabaseManager {
    /// Create a new `DatabaseManager` instance
    #[must_use]
    pub fn new() -> Self {
        Self {
            connections: Mutex::new(HashMap::new()),
        }
    }

    /// Resolve a connection by name. If name is None, resolves the default connection.
    pub fn connection(&self, name: Option<&str>) -> Result<Arc<dyn Connection>, AppError> {
        let conn_name = name.unwrap_or("default");

        {
            let conns = self
                .connections
                .lock()
                .map_err(|e| internal_error(format!("Failed to lock connections map: {e}")))?;

            if let Some(conn) = conns.get(conn_name) {
                return Ok(conn.clone());
            }
        }

        // Create new connection based on the name or config driver outside the lock
        let conn: Arc<dyn Connection> = if conn_name == "default" {
            let default_driver = crate::configs::config().database.connection.as_str();
            Self::create_connection(default_driver)?
        } else {
            Self::create_connection(conn_name)?
        };

        let mut conns = self
            .connections
            .lock()
            .map_err(|e| internal_error(format!("Failed to lock connections map: {e}")))?;

        // Double-check connection in case another thread initialized it
        if let Some(existing) = conns.get(conn_name) {
            return Ok(existing.clone());
        }

        conns.insert(conn_name.to_string(), conn.clone());
        drop(conns);
        Ok(conn)
    }

    /// Create a new connection instance for a given driver name
    fn create_connection(driver: &str) -> Result<Arc<dyn Connection>, AppError> {
        match driver {
            "sqlite" => {
                let url = resolve_sqlite_url();
                Ok(Arc::new(SqliteConnection::new(&url)))
            },
            "pgsql" | "postgres" | "postgresql" => {
                let url = resolve_pgsql_url();
                Ok(Arc::new(PostgresConnection::new(&url)))
            },
            other => Err(internal_error(format!(
                "Unsupported database connection/driver: {other}"
            ))),
        }
    }
}

impl Default for DatabaseManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper to resolve sqlite connection URL from configuration
fn resolve_sqlite_url() -> String {
    let config = crate::configs::config();
    if config.database.url.starts_with("sqlite://") {
        return config.database.url.clone();
    }
    let database = config.database.sqlite.database.trim();
    let database = if database.is_empty() {
        "db.sqlite"
    } else {
        database
    };
    format!("sqlite://{database}")
}

/// Helper to resolve pgsql connection URL from configuration
fn resolve_pgsql_url() -> String {
    let config = crate::configs::config();
    if config.database.url.starts_with("postgres://")
        || config.database.url.starts_with("postgresql://")
    {
        return config.database.url.clone();
    }
    let pgsql = &config.database.pgsql;
    let username = &pgsql.username;
    let host = &pgsql.host;
    let port = pgsql.port;
    let database = &pgsql.database;
    if pgsql.password.is_empty() {
        format!("postgres://{username}@{host}:{port}/{database}")
    } else {
        let password = &pgsql.password;
        format!("postgres://{username}:{password}@{host}:{port}/{database}")
    }
}

static DATABASE_MANAGER: OnceLock<DatabaseManager> = OnceLock::new();

/// Global database manager accessor
#[must_use]
pub fn manager() -> &'static DatabaseManager {
    DATABASE_MANAGER.get_or_init(DatabaseManager::new)
}
