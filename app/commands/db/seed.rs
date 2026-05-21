use crate::core::database::Database;
use crate::core::hash::Hash;
use crate::features::auth::repo::{create_user, find_user_by_email};
use crate::features::posts::repository::{get_all, insert, NewPostDb, PostsFilter};

const ADMIN_EMAIL: &str = "admin@example.com";
const ADMIN_PASSWORD: &str = "password";

pub async fn handle() {
    let pool = Database::connection();

    println!("Seeding database...");
    seed_admin_user(&pool).await;
    seed_posts(&pool).await;
    println!("Database seeding completed successfully!");
}

async fn seed_admin_user(pool: &crate::core::http::state::DbPool) {
    match find_user_by_email(pool, ADMIN_EMAIL).await {
        Ok(Some(_)) => {
            println!("Admin user already exists. Skipping user seeding.");
        },
        Ok(None) => {
            let hashed = Hash::make(ADMIN_PASSWORD).expect("Password hashing failed");
            match create_user(pool, ADMIN_EMAIL, &hashed).await {
                Ok(_) => {
                    println!(
                        "Admin user ('{ADMIN_EMAIL}' / '{ADMIN_PASSWORD}') created successfully!"
                    );
                },
                Err(err) => {
                    eprintln!("Failed to create admin user: {err:?}");
                    std::process::exit(1);
                },
            }
        },
        Err(err) => {
            eprintln!("Error checking for admin user: {err:?}");
            std::process::exit(1);
        },
    }
}

async fn seed_posts(pool: &crate::core::http::state::DbPool) {
    let filter = PostsFilter {
        published: None,
        title_contains: None,
    };

    match get_all(pool, filter).await {
        Ok(posts) if posts.is_empty() => {
            insert_default_posts(pool).await;
            println!("Posts seeded successfully!");
        },
        Ok(_) => {
            println!("Posts already exist in the database. Skipping post seeding.");
        },
        Err(err) => {
            eprintln!("Error querying posts: {err:?}");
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

    for post in posts {
        if let Err(err) = insert(pool, post).await {
            eprintln!("Failed to insert post: {err:?}");
            std::process::exit(1);
        }
    }
}
