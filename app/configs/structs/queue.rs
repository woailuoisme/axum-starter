use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct QueueConfig {
    pub default: String,
    pub connections: QueueConnectionsConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct QueueConnectionsConfig {
    pub sync: QueueConnectionConfig,
    pub redis: RedisQueueConnectionConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct QueueConnectionConfig {
    pub driver: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct RedisQueueConnectionConfig {
    pub driver: String,
    pub connection: String,
    pub queue: String,
    pub retry_after: u32,
}

impl QueueConfig {
    pub fn apply_env_overrides(&mut self) {
        super::super::apply_string(&mut self.default, &["QUEUE_CONNECTION"]);
        super::super::apply_string(&mut self.connections.redis.queue, &["REDIS_QUEUE"]);
        super::super::apply_u32(
            &mut self.connections.redis.retry_after,
            &["QUEUE_RETRY_AFTER"],
        );
    }
}
