use thiserror::Error;

#[derive(Debug, Error)]
pub enum QueueError {
    #[error("queue job failed: {0}")]
    Failed(String),
}

pub struct SyncQueue;

impl super::contracts::QueueConnector for SyncQueue {
    fn dispatch(&self, job: super::contracts::Job) -> Result<(), QueueError> {
        job()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::queue::contracts::QueueConnector;
    use std::sync::{Arc, Mutex};

    #[test]
    fn dispatches_sync_job_immediately() {
        let counter = Arc::new(Mutex::new(0));
        let job_counter = Arc::clone(&counter);

        SyncQueue
            .dispatch(Box::new(move || {
                *job_counter.lock().expect("counter locked") += 1;
                Ok(())
            }))
            .expect("job dispatched");

        assert_eq!(*counter.lock().expect("counter locked"), 1);
    }
}
