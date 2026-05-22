use crate::configs::apply_env;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct QueueConfig {
    pub default: String,
    #[validate(nested)]
    pub connections: QueueConnectionsConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct QueueConnectionsConfig {
    #[validate(nested)]
    pub sync: QueueConnectionConfig,
    #[validate(nested)]
    pub redis: RedisQueueConnectionConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct QueueConnectionConfig {
    pub driver: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default, Validate)]
#[serde(default)]
pub struct RedisQueueConnectionConfig {
    pub driver: String,
    pub connection: String,
    pub queue: String,
    pub retry_after: u32,
}

impl QueueConfig {
    pub fn apply_env_overrides(&mut self) {
        apply_env(&mut self.default, &["QUEUE_CONNECTION"]);
        apply_env(&mut self.connections.redis.queue, &["REDIS_QUEUE"]);
        apply_env(
            &mut self.connections.redis.retry_after,
            &["QUEUE_RETRY_AFTER"],
        );
    }
}
