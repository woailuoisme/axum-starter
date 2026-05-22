use crate::commands::output::{self, TaskStatus};
use crate::core::database::Database;
use crate::core::hash::Hash;
use crate::features::auth::repo::{create_user, find_user_by_email};
use crate::features::posts::repository::{get_all, insert, NewPostDb, PostsFilter};
use clap::Args;

const ADMIN_EMAIL: &str = "admin@example.com";
const ADMIN_PASSWORD: &str = "password";

#[derive(Args, Debug, Clone, Default)]
pub struct SeedCommand {
    /// Re-seed even if records already exist
    #[arg(long, short)]
    pub force: bool,
}

pub async fn handle(command: SeedCommand) {
    let pool = Database::connection();

    seed_admin_user(&pool, command.force).await;
    seed_posts(&pool, command.force).await;

    output::newline();
    output::info("Database seeding completed.");
    output::newline();
}

async fn seed_admin_user(pool: &crate::core::http::state::DbPool, force: bool) {
    let pb = output::spinner("Seeding admin user...");

    match find_user_by_email(pool, ADMIN_EMAIL).await {
        Ok(Some(_)) if !force => {
            pb.finish_and_clear();
            output::task("Admin user", TaskStatus::Skipped);
            output::line(&format!(
                "'{ADMIN_EMAIL}' already exists — use --force to re-seed"
            ));
        },
        Ok(_) => {
            let hashed = Hash::make(ADMIN_PASSWORD).expect("Password hashing failed");
            match create_user(pool, ADMIN_EMAIL, &hashed).await {
                Ok(_) => {
                    pb.finish_and_clear();
                    output::task("Admin user", TaskStatus::Done);
                    output::line(&format!("{ADMIN_EMAIL}  /  {ADMIN_PASSWORD}"));
                },
                Err(err) => {
                    pb.finish_and_clear();
                    output::task("Admin user", TaskStatus::Failed);
                    output::error(&format!("{err:?}"));
                    std::process::exit(1);
                },
            }
        },
        Err(err) => {
            pb.finish_and_clear();
            output::task("Admin user", TaskStatus::Failed);
            output::error(&format!("{err:?}"));
            std::process::exit(1);
        },
    }
}

async fn seed_posts(pool: &crate::core::http::state::DbPool, force: bool) {
    let filter = PostsFilter {
        published: None,
        title_contains: None,
    };

    match get_all(pool, filter).await {
        Ok(posts) if !posts.is_empty() && !force => {
            output::task("Posts", TaskStatus::Skipped);
            output::line("Records already exist — use --force to re-seed");
        },
        Ok(_) => insert_default_posts(pool).await,
        Err(err) => {
            output::task("Posts", TaskStatus::Failed);
            output::error(&format!("{err:?}"));
            std::process::exit(1);
        },
    }
}

async fn insert_default_posts(pool: &crate::core::http::state::DbPool) {
    let posts = [
        NewPostDb {
            title: "Welcome to Axum Diesel Starter".to_string(),
            body: "This is a starter template built with Axum, Diesel, and PostgreSQL/SQLite."
                .to_string(),
            published: true,
        },
        NewPostDb {
            title: "Working with Diesel Migrations".to_string(),
            body: "Diesel migrations allow you to manage schema changes in a declarative and safe way."
                .to_string(),
            published: false,
        },
    ];

    let pb = output::progress_bar(posts.len() as u64, "Seeding posts");

    for post in posts {
        let title = post.title.clone();
        if let Err(err) = insert(pool, post).await {
            pb.finish_and_clear();
            output::task(&format!("Post: {title}"), TaskStatus::Failed);
            output::error(&format!("{err:?}"));
            std::process::exit(1);
        }
        pb.inc(1);
    }

    pb.finish_and_clear();
    output::task("Posts", TaskStatus::Done);
}
