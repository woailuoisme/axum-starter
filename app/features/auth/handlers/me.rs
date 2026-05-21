// app/features/auth/handlers/me.rs
use crate::core::http::resource::JsonResource;
use crate::core::http::response::ApiResponse;
use crate::features::auth::dto::openapi_responses::{ErrorResponse, UserApiResponse};
use crate::features::auth::models::User;
use crate::features::auth::resources::user_resource::UserResource;
use axum::response::IntoResponse;

/// GET /auth/me
#[utoipa::path(
    get,
    path = "/api/v1/auth/me",
    responses(
        (status = 200, description = "Current user profile retrieved successfully", body = UserApiResponse),
        (status = 401, description = "Unauthorized - missing or invalid token", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "auth",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn me(user: User) -> impl IntoResponse {
    let user_res = UserResource::make(user);
    ApiResponse::success(user_res)
}
