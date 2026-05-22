mod db;
mod key;
mod output;
mod serve;

use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser, Debug)]
#[command(
    name = "artisan",
    about = "Artisan CLI — Laravel-style command runner for Axum",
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

    /// Generate a new application / JWT secret key
    #[command(name = "key:generate")]
    KeyGenerate,
}

pub async fn run() {
    let cli = Cli::parse();

    // Print banner (name + version from Cargo.toml)
    output::banner(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));

    let command = cli.command.unwrap_or_default();

    match command {
        Commands::Serve(cmd) => serve::handle(cmd).await,
        Commands::DbMigrate => db::migrate::handle().await,
        Commands::DbSeed(cmd) => db::seed::handle(cmd).await,
        Commands::KeyGenerate => key::generate::handle(),
    }
}

impl Default for Commands {
    fn default() -> Self {
        Self::Serve(serve::ServeCommand::default())
    }
}

/// Print available commands hint when no subcommand is given.
/// (clap already prints help; this is just for the default serve path)
#[allow(dead_code)]
fn print_hint() {
    println!(
        "  Run {} for a full list of commands.\n",
        "artisan --help".cyan()
    );
}
