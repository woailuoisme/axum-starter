use super::services::{ScheduleError, ScheduledTask};

pub trait Scheduler {
    fn command(&self, name: impl Into<String>, task: ScheduledTask) -> Result<(), ScheduleError>;
    fn run(&self) -> Result<usize, ScheduleError>;
}
