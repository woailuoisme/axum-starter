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

impl super::contracts::LoggingBootstrapper for TracingLogging {
    fn init(&self) {
        let filter = tracing_subscriber::EnvFilter::try_new(&self.filter)
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("laxum=debug"));

        if self.json {
            tracing_subscriber::registry()
                .with(filter)
                .with(tracing_subscriber::fmt::layer().json())
                .init();
        } else {
            tracing_subscriber::registry()
                .with(filter)
                .with(tracing_subscriber::fmt::layer())
                .init();
        }
    }
}
