pub mod contracts;
pub mod facades;
pub mod repository;
pub mod services;

pub use contracts::{ConfigError, ConfigRepository};
pub use facades::Config;
pub use repository::Repository;
pub use services::ConfigServiceProvider;

/// Returns the static Config structure for backwards compatibility.
#[must_use]
pub fn config() -> &'static crate::configs::Config {
    crate::configs::config()
}
