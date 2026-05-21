pub use crate::configs::Config;

pub async fn config() -> &'static Config {
    crate::configs::config()
}
