pub mod api;
pub mod middleware;
pub mod openapi;
pub mod web;

pub use middleware::logging_middleware;
pub use openapi::ApiDoc;

use crate::core::exceptions;
use crate::core::http::response::ApiResponse;
use crate::core::http::state::AppState;
use axum::http::HeaderName;
use axum::{response::IntoResponse, Router};
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    propagate_header::PropagateHeaderLayer,
    request_id::{MakeRequestUuid, SetRequestIdLayer},
};

async fn handle_404() -> impl IntoResponse {
    ApiResponse::<()>::error(404, "Route not found", None)
}

pub fn app_router(state: AppState) -> Router {
    Router::new()
        .nest("/api/v1", api::router(state))
        .merge(web::router())
        .layer(axum::middleware::map_response(
            exceptions::json_error_middleware,
        ))
        .layer(tower_http::catch_panic::CatchPanicLayer::custom(
            exceptions::handle_panic,
        ))
        .layer(axum::middleware::from_fn(logging_middleware))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods(Any),
        )
        .layer(CompressionLayer::new())
        .layer(PropagateHeaderLayer::new(HeaderName::from_static(
            "x-request-id",
        )))
        .layer(SetRequestIdLayer::new(
            HeaderName::from_static("x-request-id"),
            MakeRequestUuid,
        ))
        .fallback(handle_404)
}
