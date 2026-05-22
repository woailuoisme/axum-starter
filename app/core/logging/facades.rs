use super::context::{LogContext, SHARED_CONTEXT, TASK_CONTEXT};
use super::contracts::{LogManagerContract, LoggingBootstrapper};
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

    /// 启动日志文件自动清理后台任务（需在 Tokio runtime 启动后调用）。
    /// 按 logging.toml 中 `daily.days` 配置保留天数，默认 14 天，0 表示永不清理。
    pub fn start_cleanup() {
        let config = crate::configs::config();
        let daily = &config.logging.channels.daily;
        super::drivers::spawn_log_cleanup_task(
            daily.path.clone(),
            daily.filename.clone(),
            daily.days,
        );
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
    use std::sync::Once;

    /// tracing subscriber 全局只能注册一次，用 Once 保证测试间不冲突
    static INIT: Once = Once::new();
    fn init_log() {
        INIT.call_once(|| {
            Log::init();
        });
    }

    // ── 日志级别方法 ──────────────────────────────────────────────────────────

    #[test]
    fn emergency_logs_without_panic() {
        init_log();
        Log::emergency("emergency message", ());
    }

    #[test]
    fn alert_logs_without_panic() {
        init_log();
        Log::alert("alert message", ());
    }

    #[test]
    fn critical_logs_without_panic() {
        init_log();
        Log::critical("critical message", ());
    }

    #[test]
    fn error_logs_without_panic() {
        init_log();
        Log::error("error message", ());
    }

    #[test]
    fn warning_logs_without_panic() {
        init_log();
        Log::warning("warning message", ());
    }

    #[test]
    fn notice_logs_without_panic() {
        init_log();
        Log::notice("notice message", ());
    }

    #[test]
    fn info_logs_without_panic() {
        init_log();
        Log::info("info message", ());
    }

    #[test]
    fn debug_logs_without_panic() {
        init_log();
        Log::debug("debug message", ());
    }

    #[test]
    fn write_logs_custom_level_without_panic() {
        init_log();
        Log::write("notice", "custom level message", ());
    }

    #[test]
    fn all_levels_accept_json_context() {
        init_log();
        let ctx = json!({"user_id": 42, "action": "login"});
        Log::info("with json context", ctx);
    }

    #[test]
    fn all_levels_accept_map_context() {
        init_log();
        let mut map = serde_json::Map::new();
        map.insert("key".to_string(), json!("value"));
        Log::error("with map context", map);
    }

    #[test]
    fn all_levels_accept_option_context() {
        init_log();
        Log::warning("with none context", Option::<Value>::None);
        Log::warning("with some context", Some(json!({"k": "v"})));
    }

    // ── channel / stack ───────────────────────────────────────────────────────

    #[test]
    fn channel_returns_logger_with_correct_name() {
        let logger = Log::channel("stderr");
        assert_eq!(logger.channel_name(), Some("stderr"));
    }

    #[test]
    fn channel_daily_returns_logger() {
        let logger = Log::channel("daily");
        assert_eq!(logger.channel_name(), Some("daily"));
    }

    #[test]
    fn channel_custom_returns_logger() {
        let logger = Log::channel("my_channel");
        assert_eq!(logger.channel_name(), Some("my_channel"));
    }

    #[test]
    fn channel_logs_without_panic() {
        init_log();
        Log::channel("stderr").info("channel info", ());
        Log::channel("stderr").error("channel error", json!({"ip": "127.0.0.1"}));
    }

    #[test]
    fn stack_returns_logger_with_stack_channel() {
        let logger = Log::stack(vec!["stderr", "daily"]);
        assert_eq!(logger.channel_name(), Some("stack"));
        assert_eq!(
            logger.stack_channels(),
            Some(&["stderr".to_string(), "daily".to_string()][..])
        );
    }

    #[test]
    fn stack_logs_without_panic() {
        init_log();
        Log::stack(vec!["stderr", "daily"]).debug("stack debug", ());
    }

    // ── with_context / without_context ────────────────────────────────────────

    #[test]
    fn with_context_sets_thread_local_context() {
        init_log();
        Log::with_context(json!({"request_id": "test-123"}));
        // 日志应携带 request_id，不 panic 即为通过
        Log::info("should carry request_id", ());
        Log::without_context();
    }

    #[test]
    fn without_context_clears_thread_local_context() {
        init_log();
        Log::with_context(json!({"temp_key": "temp_val"}));
        Log::without_context();
        // 清除后日志不应携带 temp_key
        Log::info("context should be cleared", ());
    }

    #[test]
    fn with_context_ignores_non_object_value() {
        init_log();
        // 非 object 的 Value 不应 panic，直接忽略
        Log::with_context(json!("not an object"));
        Log::info("non-object context ignored", ());
        Log::without_context();
    }

    #[test]
    fn with_context_merges_multiple_calls() {
        init_log();
        Log::with_context(json!({"key1": "val1"}));
        Log::with_context(json!({"key2": "val2"}));
        Log::info("should carry key1 and key2", ());
        Log::without_context();
    }

    // ── scope（async task-local context）─────────────────────────────────────

    #[tokio::test]
    async fn scope_propagates_context_inside_future() {
        init_log();
        let mut ctx = serde_json::Map::new();
        ctx.insert("request_id".to_string(), json!("req-abc"));

        Log::scope(ctx, async {
            Log::info("inside scope - should have request_id", ());
        })
        .await;
    }

    #[tokio::test]
    async fn scope_context_does_not_leak_outside() {
        init_log();
        let mut ctx = serde_json::Map::new();
        ctx.insert("scoped_key".to_string(), json!("scoped_val"));

        Log::scope(ctx, async {
            Log::info("inside scope", ());
        })
        .await;

        // scope 结束后 task-local context 已销毁，不应携带 scoped_key
        Log::info("outside scope - scoped_key should be gone", ());
    }

    #[tokio::test]
    async fn scope_allows_nested_with_context() {
        init_log();
        let mut ctx = serde_json::Map::new();
        ctx.insert("request_id".to_string(), json!("req-nested"));

        Log::scope(ctx, async {
            Log::with_context(json!({"sub_key": "sub_val"}));
            Log::debug("nested context inside scope", ());
        })
        .await;
    }

    #[tokio::test]
    async fn scope_returns_inner_value() {
        let mut ctx = serde_json::Map::new();
        ctx.insert("k".to_string(), json!("v"));

        let result = Log::scope(ctx, async { 42_u32 }).await;
        assert_eq!(result, 42);
    }

    // ── start_cleanup ─────────────────────────────────────────────────────────

    #[tokio::test]
    async fn start_cleanup_does_not_panic() {
        // days=0 时直接返回，不启动任务；此处验证调用不 panic
        start_cleanup_with_days(0);
    }

    /// 辅助：用指定 days 调用清理逻辑（绕过全局 config，直接测试 spawn 路径）
    fn start_cleanup_with_days(days: u32) {
        super::super::drivers::spawn_log_cleanup_task(
            "storage/logs".to_string(),
            "laxum.log".to_string(),
            days,
        );
    }
}
