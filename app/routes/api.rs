use crate::core::http::state::AppState;
use crate::features::{auth, posts};
use axum::Router;

pub fn router(state: AppState) -> Router {
    Router::new()
        .nest("/posts", posts::router())
        .nest("/auth", auth::router(state.clone()))
        .with_state(state)
}
