use crate::core::config::config;
use crate::core::database::Database;
use crate::core::http::state::AppState;
use crate::routes::app_router;
use clap::Args;
use std::net::SocketAddr;

#[derive(Args, Debug, Clone, Default)]
pub struct ServeCommand {
    /// Host to bind to
    #[arg(long)]
    pub host: Option<String>,

    /// Port to bind to
    #[arg(long)]
    pub port: Option<u16>,
}

pub async fn handle(command: ServeCommand) {
    let app_config = config().await;
    let pool = Database::connection();

    if let Err(err) = Database::migrate(&pool).await {
        tracing::error!("Failed to run migrations: {:?}", err);
        return;
    }

    let state = AppState { pool };
    let app = app_router(state);
    let host = command
        .host
        .as_deref()
        .unwrap_or_else(|| app_config.server_host());
    let port = command.port.unwrap_or_else(|| app_config.server_port());
    let address = format!("{host}:{port}");
    let socket_addr: SocketAddr = address.parse().expect("Unable to parse socket address");

    tracing::info!("listening on http://{}", socket_addr);

    let listener = tokio::net::TcpListener::bind(socket_addr)
        .await
        .expect("Failed to bind");

    axum::serve(listener, app)
        .await
        .expect("Server failed to run");
}
