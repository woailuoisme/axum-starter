use super::context::{LogContext, SHARED_CONTEXT, TASK_CONTEXT};
use super::contracts::LoggingBootstrapper;
use super::drivers::Logger;
use super::manager::manager;
use serde_json::Value;
use std::sync::{Arc, Mutex};

pub struct Log;

impl Log {
    /// Initialize logging configuration
    pub fn init() {
        super::drivers::TracingLogging::from_config().init();
    }

    /// Select a specific channel (e.g., `Log::channel("stderr").info(...)`)
    #[must_use]
    pub fn channel(name: impl Into<String>) -> Logger {
        manager().channel(name)
    }

    /// Dynamically log to multiple channels (e.g., `Log::stack(vec!["stderr", "daily"]).info(...)`)
    #[must_use]
    pub fn stack(channels: Vec<impl Into<String>>) -> Logger {
        manager().stack(channels)
    }

    /// Add shared context to the current request/thread scope
    pub fn with_context(context: Value) {
        if let Some(obj) = context.as_object() {
            // Try updating task-local context
            let task_res = TASK_CONTEXT.try_with(|ctx| {
                if let Ok(mut guard) = ctx.lock() {
                    for (k, v) in obj {
                        guard.insert(k.clone(), v.clone());
                    }
                }
            });

            // Fallback to thread-local context
            if task_res.is_err() {
                SHARED_CONTEXT.with(|ctx| {
                    let mut map = ctx.borrow_mut();
                    for (k, v) in obj {
                        map.insert(k.clone(), v.clone());
                    }
                });
            }
        }
    }

    /// Clear context from the current request/thread scope
    pub fn without_context() {
        let _ = TASK_CONTEXT.try_with(|ctx| {
            if let Ok(mut guard) = ctx.lock() {
                guard.clear();
            }
        });
        SHARED_CONTEXT.with(|ctx| {
            ctx.borrow_mut().clear();
        });
    }

    /// Run an async block with scoped task-local context
    pub async fn scope<F, R>(context: serde_json::Map<String, Value>, future: F) -> R
    where
        F: std::future::Future<Output = R>,
    {
        let arc_ctx = Arc::new(Mutex::new(context));
        TASK_CONTEXT.scope(arc_ctx, future).await
    }

    pub fn emergency(message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().emergency(message, context);
    }

    pub fn alert(message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().alert(message, context);
    }

    pub fn critical(message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().critical(message, context);
    }

    pub fn error(message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().error(message, context);
    }

    pub fn warning(message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().warning(message, context);
    }

    pub fn notice(message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().notice(message, context);
    }

    pub fn info(message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().info(message, context);
    }

    pub fn debug(message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().debug(message, context);
    }

    pub fn write(level: &str, message: impl std::fmt::Display, context: impl LogContext) {
        manager().default_logger().write(level, message, context);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn test_logging_facade() {
        Log::info("Testing info level log without context", ());
        Log::error(
            "Testing error level log with value context",
            json!({"user_id": 42}),
        );

        Log::channel("custom_channel")
            .warning("Testing custom channel warning", json!({"ip": "127.0.0.1"}));
        Log::stack(vec!["daily", "slack"]).debug("Testing stack debug log", ());

        // Test global / thread-local context
        Log::with_context(json!({"global_key": "global_val"}));
        Log::info("Should include global_key", ());
        Log::without_context();
        Log::info("Should not include global_key anymore", ());

        // Test task-local async context scope propagation
        let mut context = serde_json::Map::new();
        context.insert("request_id".to_string(), json!("req-999"));

        Log::scope(context, async {
            Log::info("Inside task context scope - should have request_id", ());

            // Nested context update
            Log::with_context(json!({"sub_key": "sub_val"}));
            Log::debug("Inside scope - should have request_id and sub_key", ());
        })
        .await;

        Log::info("Outside task context scope - should be clean", ());
    }
}
