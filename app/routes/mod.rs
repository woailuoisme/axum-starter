pub mod api;
pub mod web;

use crate::core::exceptions;
use crate::core::http::state::AppState;
use axum::http::HeaderName;
use axum::{response::IntoResponse, Json, Router};
use serde_json::json;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    propagate_header::PropagateHeaderLayer,
    request_id::{MakeRequestUuid, SetRequestIdLayer},
    trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer},
};
use tracing::Level;
use utoipa::{Modify, OpenApi};

use crate::features::auth::dto::openapi_responses::{
    ErrorResponse, LoginApiResponse, MessageApiResponse, MessageData, UserApiResponse,
    ValidationErrorResponse,
};
use crate::features::auth::dto::request::{
    LoginPayload, SendOtpPayload, UpdateProfilePayload, VerifyOtpPayload,
};
use crate::features::auth::resources::login_resource::LoginResource;
use crate::features::auth::resources::user_resource::UserResource;
use crate::features::posts::handlers::{CreatePostRequest, ListPostsResponse, PostResponse};

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer,
                    ),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::features::posts::handlers::create_post::create_post,
        crate::features::posts::handlers::get_post::get_post,
        crate::features::posts::handlers::list_posts::list_posts,
        crate::features::auth::handlers::sign_in::sign_in,
        crate::features::auth::handlers::sign_out::sign_out,
        crate::features::auth::handlers::me::me,
        crate::features::auth::handlers::update_profile::update_profile,
        crate::features::auth::handlers::send_otp_email::send_otp_email,
        crate::features::auth::handlers::verify_otp::verify_otp,
    ),
    components(schemas(
        CreatePostRequest,
        PostResponse,
        ListPostsResponse,
        LoginPayload,
        UpdateProfilePayload,
        SendOtpPayload,
        VerifyOtpPayload,
        LoginResource,
        UserResource,
        MessageData,
        MessageApiResponse,
        UserApiResponse,
        LoginApiResponse,
        ErrorResponse,
        ValidationErrorResponse,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "posts", description = "Posts management endpoints"),
        (name = "auth", description = "Authentication and user management endpoints")
    ),
    info(
        title = "Axum Diesel Starter",
        version = "0.1.0",
        description = "Production-ready Axum + Diesel starter — Feature-First architecture"
    )
)]
pub struct ApiDoc;

async fn handle_404() -> impl IntoResponse {
    (
        axum::http::StatusCode::NOT_FOUND,
        Json(json!({
            "success": false,
            "code": 404,
            "message": "Route not found"
        })),
    )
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
        .layer(
            TraceLayer::new_for_http()
                .on_request(DefaultOnRequest::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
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
