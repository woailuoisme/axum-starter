use super::contracts::LogManagerContract;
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
}

impl LogManagerContract for LogManager {
    /// Resolve a logger for a specific channel name
    fn channel(&self, name: impl Into<String>) -> Logger {
        let name_str = name.into();
        let config = crate::configs::config();

        // Dynamically resolve stack driver vs normal driver from logging.toml
        if name_str == "stack" {
            let stack_channels = config.logging.channels.stack.channels.clone();
            Logger::new().channel("stack").stack(stack_channels)
        } else if name_str == "stderr" {
            Logger::new().channel("stderr")
        } else if name_str == "daily" {
            // daily channel：写入按天轮转的文件（由 tracing.rs 中的 file appender 处理）
            Logger::new().channel("daily")
        } else {
            // Fallback for custom channel name
            Logger::new().channel(name_str)
        }
    }

    /// Dynamically create a stack logger with custom channels
    fn stack(&self, channels: Vec<impl Into<String>>) -> Logger {
        let channels_vec: Vec<String> = channels.into_iter().map(Into::into).collect();
        Logger::new().channel("stack").stack(channels_vec)
    }

    /// Resolve the default logger configured in logging.toml
    fn default_logger(&self) -> Logger {
        let config = crate::configs::config();
        self.channel(config.logging.default.clone())
    }
}

/// Global helper to get the `LogManager` instance
#[must_use]
pub fn manager() -> &'static LogManager {
    LOG_MANAGER.get_or_init(LogManager::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_manager() {
        let mgr = LogManager::new();
        assert!(std::mem::size_of_val(&mgr) == 0); // Zero-sized type
    }

    #[test]
    fn gets_default_logger() {
        let mgr = manager();
        let logger = mgr.default_logger();
        assert!(logger.channel_name().is_some());
    }

    #[test]
    fn gets_channel_logger() {
        let mgr = manager();
        let logger = mgr.channel("stderr");
        assert_eq!(logger.channel_name(), Some("stderr"));
    }

    #[test]
    fn creates_stack_logger() {
        let mgr = manager();
        let logger = mgr.stack(vec!["stderr", "daily"]);
        assert_eq!(logger.channel_name(), Some("stack"));
    }
}
