use crate::commands::output;
use crate::core::database::Database;
use crate::core::http::state::AppState;
use crate::routes::app_router;
use clap::Args;
use std::net::SocketAddr;

#[derive(Args, Debug, Clone, Default)]
pub struct ServeCommand {
    /// Host to bind to (overrides `APP_HOST` / app.toml)
    #[arg(long)]
    pub host: Option<String>,

    /// Port to bind to (overrides `APP_PORT` / app.toml)
    #[arg(long)]
    pub port: Option<u16>,
}

pub async fn handle(command: ServeCommand) {
    let config = crate::configs::config();
    let pool = Database::connection();

    if let Err(err) = Database::migrate(&pool).await {
        output::error(&format!("Failed to run migrations: {err:?}"));
        std::process::exit(1);
    }

    let state = AppState { pool };
    let app = app_router(state);

    let host = command
        .host
        .as_deref()
        .unwrap_or_else(|| config.server_host())
        .to_string();
    let port = command.port.unwrap_or_else(|| config.server_port());
    let addr = format!("{host}:{port}");
    let socket_addr: SocketAddr = addr.parse().expect("Unable to parse socket address");

    // Print environment info table before starting
    output::table(
        ("Key", "Value"),
        &[
            ("Environment", config.app.env.as_str()),
            ("Debug", if config.app.debug { "true" } else { "false" }),
            ("Database", config.database.connection.as_str()),
            ("URL", &format!("http://{socket_addr}")),
        ],
    );
    output::newline();
    output::info(&format!("Server running at http://{socket_addr}"));
    output::info("Press Ctrl+C to stop.");
    output::newline();

    let listener = tokio::net::TcpListener::bind(socket_addr)
        .await
        .expect("Failed to bind");

    axum::serve(listener, app)
        .await
        .expect("Server failed to run");
}
