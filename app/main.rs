use tracing_subscriber::prelude::*;

#[tokio::main]
async fn main() {
    // Initialize tracing for logging
    init_tracing();

    // Run commands CLI
    laxum::commands::run().await;
}

// Function to initialize tracing
fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "laxum=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}
