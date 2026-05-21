use axum::{
    routing::{get, post},
    Router,
};

use crate::core::http::state::AppState;

pub mod handlers;
pub mod model;
pub mod repository;
pub mod resources;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(handlers::create_post))
        .route("/", get(handlers::list_posts))
        .route("/{id}", get(handlers::get_post))
}
