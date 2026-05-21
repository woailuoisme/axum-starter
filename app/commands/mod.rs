mod db;
mod key;
mod migrate;
mod serve;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "artisan", about = "Laravel Artisan-like CLI in Axum", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Start the Axum web server
    Serve(serve::ServeCommand),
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
    let command = cli.command.unwrap_or_default();

    match command {
        Commands::Serve(command) => serve::handle(command).await,
        Commands::Migrate => migrate::handle().await,
        Commands::DbSeed => db::seed::handle().await,
        Commands::KeyGenerate => key::generate::handle(),
    }
}

impl Default for Commands {
    fn default() -> Self {
        Self::Serve(serve::ServeCommand::default())
    }
}
