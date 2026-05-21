use super::services::QueueError;

pub type Job = Box<dyn FnOnce() -> Result<(), QueueError> + Send + 'static>;

pub trait QueueConnector {
    fn dispatch(&self, job: Job) -> Result<(), QueueError>;
}
