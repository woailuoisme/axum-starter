use crate::commands::output::{self, TaskStatus};
use crate::core::database::Database;

pub async fn handle() {
    let pb = output::spinner("Running database migrations...");
    let pool = Database::connection();

    match Database::migrate(&pool).await {
        Ok(()) => {
            pb.finish_and_clear();
            output::task("Database migrations", TaskStatus::Done);
        },
        Err(err) => {
            pb.finish_and_clear();
            output::task("Database migrations", TaskStatus::Failed);
            output::error(&format!("{err:?}"));
            std::process::exit(1);
        },
    }

    output::newline();
}
