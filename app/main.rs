#[tokio::main]
async fn main() {
    laxum::core::logging::Log::init();

    // Run commands CLI
    laxum::commands::run().await;
}
