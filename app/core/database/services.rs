use crate::core::exceptions::AppError;

/// `DatabaseServiceProvider` initializes and prepares database connections
pub struct DatabaseServiceProvider;

impl DatabaseServiceProvider {
    /// Boot the database services and verify health of the default connection
    pub async fn boot() -> Result<(), AppError> {
        let default_conn = crate::core::database::manager::manager().connection(None)?;
        if let Err(e) = default_conn.ping().await {
            tracing::warn!("Database connection ping failed during boot: {:?}", e);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::core::database::manager::manager;
    use crate::core::http::state::DbPool;

    #[test]
    fn resolves_sqlite_connection_by_name() {
        let conn = manager().connection(Some("sqlite"));
        assert!(conn.is_ok());
        let conn = conn.unwrap();
        assert!(matches!(conn.pool(), DbPool::Sqlite(_)));
    }
}
