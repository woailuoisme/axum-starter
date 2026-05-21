use super::contracts::Scheduler;
use super::services::{InMemoryScheduler, ScheduleError, ScheduledTask};

pub struct Schedule;

impl Schedule {
    pub fn command(
        name: impl Into<String>,
        task: impl Fn() -> Result<(), ScheduleError> + Send + Sync + 'static,
    ) -> Result<(), ScheduleError> {
        InMemoryScheduler.command(name, ScheduledTask::new(task))
    }

    pub fn run() -> Result<usize, ScheduleError> {
        InMemoryScheduler.run()
    }
}
