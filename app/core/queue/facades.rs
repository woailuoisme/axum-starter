use super::contracts::{Job, QueueConnector};
use super::services::{QueueError, SyncQueue};

pub struct Queue;

impl Queue {
    pub fn dispatch(job: Job) -> Result<(), QueueError> {
        SyncQueue.dispatch(job)
    }

    pub fn dispatch_sync(
        job: impl FnOnce() -> Result<(), QueueError> + Send + 'static,
    ) -> Result<(), QueueError> {
        Self::dispatch(Box::new(job))
    }
}
