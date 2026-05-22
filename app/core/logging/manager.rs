use super::drivers::Logger;
use std::sync::OnceLock;

pub static LOG_MANAGER: OnceLock<LogManager> = OnceLock::new();

#[derive(Debug, Default)]
pub struct LogManager;

impl LogManager {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Resolve a logger for a specific channel name
    #[must_use]
    pub fn channel(&self, name: impl Into<String>) -> Logger {
        let name_str = name.into();
        let config = crate::configs::config();

        // Dynamically resolve stack driver vs normal driver from logging.toml
        if name_str == "stack" {
            let stack_channels = config.logging.channels.stack.channels.clone();
            Logger::new().channel("stack").stack(stack_channels)
        } else if name_str == "stderr" {
            Logger::new().channel("stderr")
        } else {
            // Fallback for custom channel name
            Logger::new().channel(name_str)
        }
    }

    /// Dynamically create a stack logger with custom channels
    #[must_use]
    pub fn stack(&self, channels: Vec<impl Into<String>>) -> Logger {
        let channels_vec: Vec<String> = channels.into_iter().map(Into::into).collect();
        Logger::new().channel("stack").stack(channels_vec)
    }

    /// Resolve the default logger configured in logging.toml
    #[must_use]
    pub fn default_logger(&self) -> Logger {
        let config = crate::configs::config();
        self.channel(config.logging.default.clone())
    }
}

/// Global helper to get the `LogManager` instance
#[must_use]
pub fn manager() -> &'static LogManager {
    LOG_MANAGER.get_or_init(LogManager::new)
}
