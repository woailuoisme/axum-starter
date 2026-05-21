use crate::core::http::response::ApiResponse;
use crate::routes::ApiDoc;
use axum::{response::IntoResponse, routing::get, Json, Router};
use serde_json::json;
use utoipa::OpenApi;
use utoipa_redoc::{Redoc, Servable as RedocServable};
use utoipa_scalar::{Scalar, Servable as ScalarServable};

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

async fn trigger_panic() -> impl IntoResponse {
    panic!("intentional panic");
    #[allow(unreachable_code)]
    axum::http::StatusCode::OK
}

pub fn router() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health/ready", get(ready))
        .route("/debug/panic", get(trigger_panic))
        .route("/docs/openapi.json", get(openapi_json))
        .merge(Redoc::with_url("/docs/redoc", ApiDoc::openapi()))
        .merge(Scalar::with_url("/docs/scalar", ApiDoc::openapi()))
}
