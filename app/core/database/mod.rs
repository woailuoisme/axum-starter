pub mod connectors;
pub mod contracts;
pub mod facades;
pub mod manager;
pub mod schema;
pub mod services;
pub mod types;

// Backwards compatibility for integration tests
pub use connectors::connection;

pub use connectors::{PostgresConnection, SqliteConnection};
pub use contracts::Connection;
pub use facades::Database;
pub use manager::{manager, DatabaseManager};
pub use services::DatabaseServiceProvider;
