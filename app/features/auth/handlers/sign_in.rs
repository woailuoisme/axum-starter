// app/features/auth/handlers/sign_in.rs
use crate::core::request::FormRequest;
use crate::core::resource::JsonResource;
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::dto::openapi_responses::{
    ErrorResponse, LoginApiResponse, ValidationErrorResponse,
};
use crate::features::auth::dto::request::LoginPayload;
use crate::features::auth::errors::AuthError;
use crate::features::auth::jwt::encode_token;
use crate::features::auth::repo::find_user_by_email;
use crate::features::auth::resources::login_resource::LoginResource;
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{extract::State, response::IntoResponse};

/// POST /auth/sign-in
#[utoipa::path(
    post,
    path = "/api/v1/auth/sign-in",
    request_body = LoginPayload,
    responses(
        (status = 200, description = "Logged in successfully", body = LoginApiResponse),
        (status = 401, description = "Invalid credentials", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ValidationErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "auth"
)]
pub async fn sign_in(
    State(state): State<AppState>,
    FormRequest(payload): FormRequest<LoginPayload>,
) -> Result<impl IntoResponse, AuthError> {
    let user = find_user_by_email(&state.pool, &payload.email)
        .await?
        .ok_or(AuthError::InvalidCredentials)?;

    let is_valid = match PasswordHash::new(&user.password_hash) {
        Ok(parsed_hash) => Argon2::default()
            .verify_password(payload.password.as_bytes(), &parsed_hash)
            .is_ok(),
        Err(_) => false,
    };

    if !is_valid {
        return Err(AuthError::InvalidCredentials);
    }

    let secret = std::env::var("JWT_SECRET")
        .or_else(|_| std::env::var("APP_KEY"))
        .unwrap_or_else(|_| "secret".to_string());
    let token = encode_token(user.id, &user.email, &secret)
        .map_err(|e| AuthError::Internal(format!("Token encoding error: {e}")))?;

    let login_res = LoginResource::make((token, user));
    Ok(ApiResponse::success(login_res))
}
