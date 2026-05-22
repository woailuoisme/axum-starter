mod db;
mod jwt;
mod output;
mod serve;

use clap::{CommandFactory, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "laxum",
    about = "Laxum CLI — Laravel-style command runner for Axum",
    long_about = None,
    version,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Start the HTTP server
    Serve(serve::ServeCommand),

    /// Run pending database migrations
    #[command(name = "db:migrate")]
    DbMigrate,

    /// Seed the database with default records
    #[command(name = "db:seed")]
    DbSeed(db::seed::SeedCommand),

    /// Generate a new JWT secret key
    #[command(name = "jwt:generate")]
    JwtGenerate,
}

pub async fn run() {
    let cli = Cli::parse();

    let Some(command) = cli.command else {
        let mut cmd = Cli::command();
        cmd.print_help().unwrap();
        println!();
        std::process::exit(0);
    };

    // Print banner (name + version from Cargo.toml)
    output::banner(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));

    match command {
        Commands::Serve(cmd) => serve::handle(cmd).await,
        Commands::DbMigrate => db::migrate::handle().await,
        Commands::DbSeed(cmd) => db::seed::handle(cmd).await,
        Commands::JwtGenerate => jwt::generate::handle(),
    }
}
