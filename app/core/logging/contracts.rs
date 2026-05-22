/// Logging bootstrapper contract - initializes logging configuration
pub trait LoggingBootstrapper {
    fn init(&self);
}

/// Logger contract - defines the interface for all logging drivers
pub trait LoggerContract: Send + Sync {
    /// Log an emergency message (system is unusable)
    fn emergency(&self, message: impl std::fmt::Display, context: impl super::context::LogContext);

    /// Log an alert message (action must be taken immediately)
    fn alert(&self, message: impl std::fmt::Display, context: impl super::context::LogContext);

    /// Log a critical message (critical conditions)
    fn critical(&self, message: impl std::fmt::Display, context: impl super::context::LogContext);

    /// Log an error message (error conditions)
    fn error(&self, message: impl std::fmt::Display, context: impl super::context::LogContext);

    /// Log a warning message (warning conditions)
    fn warning(&self, message: impl std::fmt::Display, context: impl super::context::LogContext);

    /// Log a notice message (normal but significant condition)
    fn notice(&self, message: impl std::fmt::Display, context: impl super::context::LogContext);

    /// Log an info message (informational messages)
    fn info(&self, message: impl std::fmt::Display, context: impl super::context::LogContext);

    /// Log a debug message (debug-level messages)
    fn debug(&self, message: impl std::fmt::Display, context: impl super::context::LogContext);

    /// Log a message at a specific level
    fn log(
        &self,
        level: &str,
        message: impl std::fmt::Display,
        context: impl super::context::LogContext,
    );
}

/// Log manager contract - manages multiple logger instances
pub trait LogManagerContract {
    /// Get a logger for a specific channel
    fn channel(&self, name: impl Into<String>) -> super::drivers::Logger;

    /// Create a stack logger with multiple channels
    fn stack(&self, channels: Vec<impl Into<String>>) -> super::drivers::Logger;

    /// Get the default logger
    fn default_logger(&self) -> super::drivers::Logger;
}
