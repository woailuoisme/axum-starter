use crate::core::logging::context::{add_value_to_map, get_global_context, LogContext};
use serde_json::Value;

/// A channel-specific or stack-specific logger instance mimicking Laravel's Logger
#[derive(Clone, Default, Debug)]
pub struct Logger {
    channel: Option<String>,
    stack: Option<Vec<String>>,
    context: Option<Value>,
}

impl Logger {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn channel(mut self, name: impl Into<String>) -> Self {
        self.channel = Some(name.into());
        self
    }

    #[must_use]
    pub fn stack(mut self, channels: Vec<impl Into<String>>) -> Self {
        self.stack = Some(channels.into_iter().map(Into::into).collect());
        self
    }

    #[must_use]
    pub fn with_context(mut self, context: Value) -> Self {
        self.context = Some(context);
        self
    }

    pub fn emergency(&self, message: impl std::fmt::Display, context: impl LogContext) {
        self.write("emergency", message, context);
    }

    pub fn alert(&self, message: impl std::fmt::Display, context: impl LogContext) {
        self.write("alert", message, context);
    }

    pub fn critical(&self, message: impl std::fmt::Display, context: impl LogContext) {
        self.write("critical", message, context);
    }

    pub fn error(&self, message: impl std::fmt::Display, context: impl LogContext) {
        self.write("error", message, context);
    }

    pub fn warning(&self, message: impl std::fmt::Display, context: impl LogContext) {
        self.write("warning", message, context);
    }

    pub fn notice(&self, message: impl std::fmt::Display, context: impl LogContext) {
        self.write("notice", message, context);
    }

    pub fn info(&self, message: impl std::fmt::Display, context: impl LogContext) {
        self.write("info", message, context);
    }

    pub fn debug(&self, message: impl std::fmt::Display, context: impl LogContext) {
        self.write("debug", message, context);
    }

    pub fn write(&self, level: &str, message: impl std::fmt::Display, context: impl LogContext) {
        // 1. Gather global context
        let mut merged_context = get_global_context();

        // 2. Merge logger instance context
        if let Some(lc) = &self.context {
            add_value_to_map(&mut merged_context, lc.clone());
        }

        // 3. Merge this specific call's context
        if let Some(cc) = context.into_context() {
            add_value_to_map(&mut merged_context, cc);
        }

        // 4. Format context and tags
        let channel_str = self
            .channel
            .clone()
            .unwrap_or_else(|| "default".to_string());
        let stack_str = self.stack.as_ref().map(|s| s.join(","));
        let context_str = if merged_context.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&merged_context).unwrap_or_default()
        };

        // 5. Emit event using tracing macros based on RFC 5424 levels
        match level {
            "emergency" => {
                if let Some(ref s) = stack_str {
                    tracing::error!(target: "logging", channel = %channel_str, stack = %s, rfc_level = "emergency", context = %context_str, "{}", message);
                } else {
                    tracing::error!(target: "logging", channel = %channel_str, rfc_level = "emergency", context = %context_str, "{}", message);
                }
            },
            "alert" => {
                if let Some(ref s) = stack_str {
                    tracing::error!(target: "logging", channel = %channel_str, stack = %s, rfc_level = "alert", context = %context_str, "{}", message);
                } else {
                    tracing::error!(target: "logging", channel = %channel_str, rfc_level = "alert", context = %context_str, "{}", message);
                }
            },
            "critical" => {
                if let Some(ref s) = stack_str {
                    tracing::error!(target: "logging", channel = %channel_str, stack = %s, rfc_level = "critical", context = %context_str, "{}", message);
                } else {
                    tracing::error!(target: "logging", channel = %channel_str, rfc_level = "critical", context = %context_str, "{}", message);
                }
            },
            "error" => {
                if let Some(ref s) = stack_str {
                    tracing::error!(target: "logging", channel = %channel_str, stack = %s, rfc_level = "error", context = %context_str, "{}", message);
                } else {
                    tracing::error!(target: "logging", channel = %channel_str, rfc_level = "error", context = %context_str, "{}", message);
                }
            },
            "warning" => {
                if let Some(ref s) = stack_str {
                    tracing::warn!(target: "logging", channel = %channel_str, stack = %s, rfc_level = "warning", context = %context_str, "{}", message);
                } else {
                    tracing::warn!(target: "logging", channel = %channel_str, rfc_level = "warning", context = %context_str, "{}", message);
                }
            },
            "notice" => {
                if let Some(ref s) = stack_str {
                    tracing::info!(target: "logging", channel = %channel_str, stack = %s, rfc_level = "notice", context = %context_str, "{}", message);
                } else {
                    tracing::info!(target: "logging", channel = %channel_str, rfc_level = "notice", context = %context_str, "{}", message);
                }
            },
            "info" => {
                if let Some(ref s) = stack_str {
                    tracing::info!(target: "logging", channel = %channel_str, stack = %s, rfc_level = "info", context = %context_str, "{}", message);
                } else {
                    tracing::info!(target: "logging", channel = %channel_str, rfc_level = "info", context = %context_str, "{}", message);
                }
            },
            "debug" => {
                if let Some(ref s) = stack_str {
                    tracing::debug!(target: "logging", channel = %channel_str, stack = %s, rfc_level = "debug", context = %context_str, "{}", message);
                } else {
                    tracing::debug!(target: "logging", channel = %channel_str, rfc_level = "debug", context = %context_str, "{}", message);
                }
            },
            _ => {
                if let Some(ref s) = stack_str {
                    tracing::info!(target: "logging", channel = %channel_str, stack = %s, rfc_level = level, context = %context_str, "{}", message);
                } else {
                    tracing::info!(target: "logging", channel = %channel_str, rfc_level = level, context = %context_str, "{}", message);
                }
            },
        }
    }
}
