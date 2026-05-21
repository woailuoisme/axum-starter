use crate::core::response::ApiResponse;
use crate::core::state::AppState;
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
use crate::features::{auth, posts};
use axum::http::HeaderName;
use axum::{response::IntoResponse, routing::get, Json, Router};
use serde_json::json;
use tower_http::{
    // 响应数据压缩中间件：根据客户端 Accept-Encoding 头部（如 gzip, br 等）自动对响应体进行压缩
    compression::CompressionLayer,
    // CORS 跨域请求处理中间件：Any 用于配置允许任意源/请求头/方法，CorsLayer 用于应用 CORS 规则
    cors::{Any, CorsLayer},
    // 请求 ID 传播中间件：将请求中的 x-request-id 自动传播/复制到响应头部，便于前后端进行链路追踪
    propagate_header::PropagateHeaderLayer,
    // 请求 ID 生成中间件：SetRequestIdLayer 用于在请求中生成并注入唯一的 UUID 请求 ID，MakeRequestUuid 为具体的 UUID 生成实现
    request_id::{MakeRequestUuid, SetRequestIdLayer},
    // HTTP 日志追踪中间件：TraceLayer 用于记录 HTTP 请求的生命周期（开始、成功、失败等日志），DefaultOnRequest/DefaultOnResponse 用于定制具体的日志输出
    trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer},
};
use tracing::Level;
use utoipa::{Modify, OpenApi};
use utoipa_redoc::{Redoc, Servable as RedocServable};
use utoipa_scalar::{Scalar, Servable as ScalarServable};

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

/// `OpenAPI` specification assembled from all feature handlers.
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

async fn ready() -> impl IntoResponse {
    (
        axum::http::StatusCode::OK,
        Json(json!({ "status": "ready" })),
    )
}

#[derive(serde::Serialize)]
struct DocsUrls {
    openapi: &'static str,
    redoc: &'static str,
    scalar: &'static str,
}

#[derive(serde::Serialize)]
struct RootResponse {
    name: &'static str,
    version: &'static str,
    status: &'static str,
    docs: DocsUrls,
}

async fn root() -> impl IntoResponse {
    ApiResponse::success(RootResponse {
        name: "Axum Diesel Starter API",
        version: "0.1.0",
        status: "up",
        docs: DocsUrls {
            openapi: "/docs/openapi.json",
            redoc: "/docs/redoc",
            scalar: "/docs/scalar",
        },
    })
}

async fn openapi_json() -> impl IntoResponse {
    Json(ApiDoc::openapi())
}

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

async fn trigger_panic() -> impl IntoResponse {
    panic!("intentional panic");
    #[allow(unreachable_code)]
    axum::http::StatusCode::OK
}

pub fn app_router(state: AppState) -> Router {
    // ── versioned API ──────────────────────────────────────────────────────────
    let api_v1 = Router::new()
        .nest("/posts", posts::router())
        .nest("/auth", auth::router(state.clone()))
        .with_state(state);

    // ── root router ────────────────────────────────────────────────────────────
    Router::new()
        // Root route
        .route("/", get(root))
        // API v1 — all business routes live under /api/v1
        .nest("/api/v1", api_v1)
        // Health probe
        .route("/health/ready", get(ready))
        // Debug panic route for testing
        .route("/debug/panic", get(trigger_panic))
        // OpenAPI JSON spec
        .route("/docs/openapi.json", get(openapi_json))
        // ReDoc UI  →  http://localhost:3000/docs/redoc
        .merge(Redoc::with_url("/docs/redoc", ApiDoc::openapi()))
        // Scalar UI →  http://localhost:3000/docs/scalar
        .merge(Scalar::with_url("/docs/scalar", ApiDoc::openapi()))
        // Global error mapping and panic handling layers
        .layer(axum::middleware::map_response(crate::core::errors::json_error_middleware))
        .layer(tower_http::catch_panic::CatchPanicLayer::custom(crate::core::errors::handle_panic))
        // HTTP Tracing / Logging
        .layer(
            TraceLayer::new_for_http()
                .on_request(DefaultOnRequest::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        // CORS Configuration (Permissive)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods(Any),
        )
        // Response Compression
        .layer(CompressionLayer::new())
        // Propagate X-Request-ID header to clients
        .layer(PropagateHeaderLayer::new(HeaderName::from_static("x-request-id")))
        // Generate X-Request-ID header for incoming requests
        .layer(SetRequestIdLayer::new(HeaderName::from_static("x-request-id"), MakeRequestUuid))
        // Fallback route for unmatched requests (404)
        .fallback(handle_404)
}
