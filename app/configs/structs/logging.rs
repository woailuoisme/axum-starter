use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct LoggingConfig {
    pub default: String,
    pub level: String,
    pub channels: LoggingChannelsConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct LoggingChannelsConfig {
    pub stack: StackLogChannelConfig,
    pub stderr: LogChannelConfig,
    pub daily: DailyLogChannelConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct StackLogChannelConfig {
    pub driver: String,
    pub channels: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct LogChannelConfig {
    pub driver: String,
}

/// Laravel 风格的 daily 日志 channel 配置
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct DailyLogChannelConfig {
    pub driver: String,
    /// 日志文件存放目录，默认 "storage/logs"
    pub path: String,
    /// 日志文件名前缀，默认 "laxum.log"
    pub filename: String,
    /// 是否以 JSON 格式写入文件，默认 false（人类可读格式）
    pub json: bool,
    /// 保留天数，超出后自动删除旧文件，默认 14 天（同 Laravel）；0 表示永不删除
    pub days: u32,
}

impl Default for DailyLogChannelConfig {
    fn default() -> Self {
        Self {
            driver: "daily".to_string(),
            path: "storage/logs".to_string(),
            filename: "laxum.log".to_string(),
            json: false,
            days: 14,
        }
    }
}

impl LoggingConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.level, &["LOG_LEVEL", "RUST_LOG"]);
    }
}
