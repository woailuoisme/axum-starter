// app/features/auth/handlers/sign_out.rs
use crate::core::http::response::ApiResponse;
use crate::features::auth::dto::openapi_responses::{ErrorResponse, MessageApiResponse};
use crate::features::auth::models::User;
use axum::response::IntoResponse;

/// POST /auth/sign-out
#[utoipa::path(
    post,
    path = "/api/v1/auth/sign-out",
    responses(
        (status = 200, description = "Signed out successfully", body = MessageApiResponse),
        (status = 401, description = "Unauthorized - missing or invalid token", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "auth",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn sign_out(_user: User) -> impl IntoResponse {
    ApiResponse::success(serde_json::json!({ "message": "signed out successfully" }))
}
