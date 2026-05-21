// app/commands/mod.rs
use crate::core::config::config;
use crate::core::db::{create_pool, run_migrations};
use crate::core::routes::app_router;
use crate::core::state::AppState;
use crate::features::auth::repo::{create_user, find_user_by_email};
use crate::features::posts::repository::{get_all, insert, NewPostDb, PostsFilter};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use clap::{Parser, Subcommand};
use std::net::SocketAddr;

#[derive(Parser, Debug)]
#[command(name = "artisan", about = "Laravel Artisan-like CLI in Axum", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Start the Axum web server
    Serve {
        /// Host to bind to
        #[arg(long)]
        host: Option<String>,

        /// Port to bind to
        #[arg(long)]
        port: Option<u16>,
    },
    /// Run pending database migrations
    Migrate,
    /// Seed the database with default records
    #[command(name = "db:seed")]
    DbSeed,
    /// Generate a new application/JWT secret key and update the .env file
    #[command(name = "key:generate")]
    KeyGenerate,
}

pub async fn run() {
    let cli = Cli::parse();

    // Default to 'serve' if no command is provided
    let command = cli.command.unwrap_or(Commands::Serve {
        host: None,
        port: None,
    });

    match command {
        Commands::Serve { host, port } => {
            let app_config = config().await;
            let db_url = app_config.db_url();
            let pool = create_pool(db_url);

            // Run pending migrations automatically when starting server
            if let Err(err) = run_migrations(&pool).await {
                tracing::error!("Failed to run migrations: {:?}", err);
                return;
            }

            let state = AppState { pool };
            let app = app_router(state);

            let host_str = host.as_deref().unwrap_or_else(|| app_config.server_host());
            let port_num = port.unwrap_or_else(|| app_config.server_port());

            let address = format!("{host_str}:{port_num}");
            let socket_addr: SocketAddr = address.parse().expect("Unable to parse socket address");

            tracing::info!("listening on http://{}", socket_addr);

            let listener = tokio::net::TcpListener::bind(socket_addr)
                .await
                .expect("Failed to bind");

            axum::serve(listener, app)
                .await
                .expect("Server failed to run");
        },
        Commands::Migrate => {
            let app_config = config().await;
            let db_url = app_config.db_url();
            let pool = create_pool(db_url);

            println!("Running database migrations...");
            match run_migrations(&pool).await {
                Ok(()) => println!("Migrations completed successfully!"),
                Err(err) => {
                    eprintln!("Error running migrations: {err:?}");
                    std::process::exit(1);
                },
            }
        },
        Commands::DbSeed => {
            let app_config = config().await;
            let db_url = app_config.db_url();
            let pool = create_pool(db_url);

            println!("Seeding database...");

            // 1. Seed Admin User
            let admin_email = "admin@example.com";
            let admin_password = "password";
            match find_user_by_email(&pool, admin_email).await {
                Ok(Some(_)) => {
                    println!("Admin user already exists. Skipping user seeding.");
                },
                Ok(None) => {
                    let hashed = hash_password(admin_password);
                    match create_user(&pool, admin_email, &hashed).await {
                        Ok(_) => println!("Admin user ('{admin_email}' / '{admin_password}') created successfully!"),
                        Err(e) => {
                            eprintln!("Failed to create admin user: {e:?}");
                            std::process::exit(1);
                        }
                    }
                },
                Err(e) => {
                    eprintln!("Error checking for admin user: {e:?}");
                    std::process::exit(1);
                },
            }

            // 2. Seed Posts
            let filter = PostsFilter {
                published: None,
                title_contains: None,
            };
            match get_all(&pool, filter).await {
                Ok(posts) => {
                    if posts.is_empty() {
                        let post1 = NewPostDb {
                            title: "Welcome to Axum Diesel Starter".to_string(),
                            body: "This is a starter template built with Axum, Diesel, and PostgreSQL/SQLite.".to_string(),
                            published: true,
                        };
                        let post2 = NewPostDb {
                            title: "Working with Diesel Migrations".to_string(),
                            body: "Diesel migrations allow you to manage schema changes in a declarative and safe way.".to_string(),
                            published: false,
                        };

                        if let Err(e) = insert(&pool, post1).await {
                            eprintln!("Failed to insert post 1: {e:?}");
                            std::process::exit(1);
                        }
                        if let Err(e) = insert(&pool, post2).await {
                            eprintln!("Failed to insert post 2: {e:?}");
                            std::process::exit(1);
                        }
                        println!("Posts seeded successfully!");
                    } else {
                        println!("Posts already exist in the database. Skipping post seeding.");
                    }
                },
                Err(e) => {
                    eprintln!("Error querying posts: {e:?}");
                    std::process::exit(1);
                },
            }
            println!("Database seeding completed successfully!");
        },
        Commands::KeyGenerate => {
            let key: Vec<u8> = (0..32).map(|_| rand::random::<u8>()).collect();
            let key_hex: String = key.iter().map(|b| format!("{b:02x}")).collect();

            if let Err(e) = update_env_file(&key_hex) {
                eprintln!("Failed to update .env file: {e:?}");
                std::process::exit(1);
            }
        },
    }
}

fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("Password hashing failed")
        .to_string()
}

fn update_env_file(key: &str) -> std::io::Result<()> {
    let env_path = std::path::Path::new(".env");
    if !env_path.exists() {
        std::fs::write(env_path, format!("APP_KEY={key}\nJWT_SECRET={key}\n"))?;
        println!("Created .env with generated key.");
        return Ok(());
    }

    let content = std::fs::read_to_string(env_path)?;
    let mut lines: Vec<String> = content
        .lines()
        .map(std::string::ToString::to_string)
        .collect();

    let mut has_app_key = false;
    let mut has_jwt_secret = false;

    for line in &mut lines {
        if line.starts_with("APP_KEY=") {
            *line = format!("APP_KEY={key}");
            has_app_key = true;
        } else if line.starts_with("JWT_SECRET=") {
            *line = format!("JWT_SECRET={key}");
            has_jwt_secret = true;
        }
    }

    if !has_app_key {
        lines.push(format!("APP_KEY={key}"));
    }
    if !has_jwt_secret {
        lines.push(format!("JWT_SECRET={key}"));
    }

    std::fs::write(env_path, lines.join("\n") + "\n")?;
    println!("Updated .env file with generated APP_KEY and JWT_SECRET.");
    Ok(())
}
