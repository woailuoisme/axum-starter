use axum_diesel_starter::core::db::{create_pool, run_migrations};
use axum_diesel_starter::core::routes::app_router;
use axum_diesel_starter::core::state::AppState;

pub struct TestApp {
    pub client: reqwest::Client,
    pub base_url: String,
    pub db_path: String,
}

impl TestApp {
    pub async fn spawn() -> Self {
        // Generate a unique SQLite database file for this test
        let db_id = uuid::Uuid::new_v4().to_string();
        let db_name = format!("test_{db_id}.db");
        let db_url = format!("sqlite://{db_name}");

        // Create connection pool and run migrations
        let pool = create_pool(&db_url);
        run_migrations(&pool)
            .await
            .expect("Failed to run migrations for test database");

        // Set up Axum router with test AppState
        let state = AppState { pool };
        let router = app_router(state);

        // Bind to an ephemeral (random free) port on localhost
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("Failed to bind to ephemeral port");
        let port = listener
            .local_addr()
            .expect("Failed to get local address")
            .port();
        let base_url = format!("http://127.0.0.1:{port}");

        // Run the server in a background task
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let client = reqwest::Client::new();

        Self {
            client,
            base_url,
            db_path: db_name,
        }
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        // Clean up the temporary SQLite database file
        let _ = std::fs::remove_file(&self.db_path);
    }
}
