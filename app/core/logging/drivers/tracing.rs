use crate::core::logging::contracts::LoggingBootstrapper;
use tracing_subscriber::prelude::*;

pub struct TracingLogging {
    filter: String,
    json: bool,
}

impl TracingLogging {
    #[must_use]
    pub fn from_config() -> Self {
        let config = crate::configs::config();
        Self {
            filter: config.logging.level.clone(),
            json: config.app.env == "production",
        }
    }
}

impl LoggingBootstrapper for TracingLogging {
    fn init(&self) {
        let filter = tracing_subscriber::EnvFilter::try_new(&self.filter)
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("laxum=debug"));

        let error_layer = tracing_error::ErrorLayer::default();

        if self.json {
            let subscriber = tracing_subscriber::registry()
                .with(filter)
                .with(error_layer)
                .with(tracing_subscriber::fmt::layer().json());
            let _ = tracing::subscriber::set_global_default(subscriber);
        } else {
            let subscriber = tracing_subscriber::registry()
                .with(filter)
                .with(error_layer)
                .with(tracing_subscriber::fmt::layer());
            let _ = tracing::subscriber::set_global_default(subscriber);
        }

        // Redirect standard log crate output to tracing subscriber
        let _ = tracing_log::LogTracer::init();
    }
}
