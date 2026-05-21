use std::sync::{Arc, Mutex, OnceLock};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScheduleError {
    #[error("schedule lock failed")]
    Lock,
    #[error("scheduled task failed: {0}")]
    Failed(String),
}

#[derive(Clone)]
pub struct ScheduledTask {
    handler: Arc<dyn Fn() -> Result<(), ScheduleError> + Send + Sync>,
}

impl ScheduledTask {
    pub fn new(task: impl Fn() -> Result<(), ScheduleError> + Send + Sync + 'static) -> Self {
        Self {
            handler: Arc::new(task),
        }
    }

    fn run(&self) -> Result<(), ScheduleError> {
        (self.handler)()
    }
}

#[derive(Clone)]
struct ScheduledCommand {
    name: String,
    task: ScheduledTask,
}

static SCHEDULED_COMMANDS: OnceLock<Mutex<Vec<ScheduledCommand>>> = OnceLock::new();

pub struct InMemoryScheduler;

impl InMemoryScheduler {
    fn commands() -> &'static Mutex<Vec<ScheduledCommand>> {
        SCHEDULED_COMMANDS.get_or_init(|| Mutex::new(Vec::new()))
    }
}

impl super::contracts::Scheduler for InMemoryScheduler {
    fn command(&self, name: impl Into<String>, task: ScheduledTask) -> Result<(), ScheduleError> {
        Self::commands()
            .lock()
            .map_err(|_| ScheduleError::Lock)?
            .push(ScheduledCommand {
                name: name.into(),
                task,
            });
        Ok(())
    }

    fn run(&self) -> Result<usize, ScheduleError> {
        let commands = Self::commands()
            .lock()
            .map_err(|_| ScheduleError::Lock)?
            .clone();

        for command in &commands {
            tracing::info!("running scheduled command: {}", command.name);
            command.task.run()?;
        }

        Ok(commands.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::schedule::contracts::Scheduler;
    use std::sync::{Arc, Mutex};

    #[test]
    fn registers_and_runs_scheduled_commands() {
        InMemoryScheduler::commands()
            .lock()
            .expect("schedule locked")
            .clear();

        let counter = Arc::new(Mutex::new(0));
        let task_counter = Arc::clone(&counter);

        InMemoryScheduler
            .command(
                "reports:daily",
                ScheduledTask::new(move || {
                    *task_counter.lock().expect("counter locked") += 1;
                    Ok(())
                }),
            )
            .expect("command scheduled");

        assert_eq!(InMemoryScheduler.run().expect("schedule run"), 1);
        assert_eq!(*counter.lock().expect("counter locked"), 1);
    }
}
