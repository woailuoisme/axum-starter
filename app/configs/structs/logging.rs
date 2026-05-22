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

impl LoggingConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.level, &["LOG_LEVEL", "RUST_LOG"]);
    }
}
