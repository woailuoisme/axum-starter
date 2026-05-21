// src/app/features/auth/mod.rs
use crate::core::http::state::AppState;
use axum::Router;

pub mod dto;
pub mod errors;
pub mod guard;
pub mod handlers;
pub mod jwt;
pub mod middleware;
pub mod models;
pub mod repo;
pub mod resources;

/// Returns a router that mounts all authentication endpoints under `/auth`.
pub fn router(state: AppState) -> Router<AppState> {
    let public = Router::new()
        .route("/sign-in", axum::routing::post(handlers::sign_in::sign_in))
        .route(
            "/send-otp-email",
            axum::routing::post(handlers::send_otp_email::send_otp_email),
        )
        .route(
            "/verify-otp",
            axum::routing::post(handlers::verify_otp::verify_otp),
        );

    let protected = Router::new()
        .route(
            "/sign-out",
            axum::routing::post(handlers::sign_out::sign_out),
        )
        .route("/me", axum::routing::get(handlers::me::me))
        .route(
            "/update-profile",
            axum::routing::patch(handlers::update_profile::update_profile),
        )
        .layer(axum::middleware::from_fn_with_state(
            state,
            guard::auth_middleware,
        ));

    public.merge(protected)
}
