use super::contracts::LoggingBootstrapper;
use super::services::TracingLogging;

pub struct Log;

impl Log {
    pub fn init() {
        TracingLogging::from_config().init();
    }
}
