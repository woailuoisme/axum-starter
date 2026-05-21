// app/features/auth/handlers/verify_otp.rs
use crate::core::request::FormRequest;
use crate::core::resource::JsonResource;
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::dto::openapi_responses::{
    ErrorResponse, LoginApiResponse, ValidationErrorResponse,
};
use crate::features::auth::dto::request::VerifyOtpPayload;
use crate::features::auth::errors::AuthError;
use crate::features::auth::jwt::encode_token;
use crate::features::auth::repo::{create_user, delete_otp, find_otp, find_user_by_email};
use crate::features::auth::resources::login_resource::LoginResource;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use axum::{extract::State, response::IntoResponse};

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AuthError::Internal(format!("Password hashing failed: {e}")))
}

/// POST /auth/verify-otp
#[utoipa::path(
    post,
    path = "/api/v1/auth/verify-otp",
    request_body = VerifyOtpPayload,
    responses(
        (status = 200, description = "OTP verified and logged in successfully", body = LoginApiResponse),
        (status = 400, description = "Invalid or expired OTP", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ValidationErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "auth"
)]
pub async fn verify_otp(
    State(state): State<AppState>,
    FormRequest(payload): FormRequest<VerifyOtpPayload>,
) -> Result<impl IntoResponse, AuthError> {
    let otp_db = find_otp(&state.pool, &payload.email)
        .await?
        .ok_or(AuthError::InvalidOtp)?;

    if otp_db.code != payload.otp {
        return Err(AuthError::InvalidOtp);
    }

    if otp_db.expires_at < chrono::Utc::now().naive_utc() {
        return Err(AuthError::ExpiredOtp);
    }

    // Delete used OTP
    delete_otp(&state.pool, &payload.email).await?;

    // Find or create user
    let user = if let Some(user) = find_user_by_email(&state.pool, &payload.email).await? {
        user
    } else {
        let random_password = uuid::Uuid::new_v4().to_string();
        let password_hash = hash_password(&random_password)?;
        create_user(&state.pool, &payload.email, &password_hash).await?
    };

    // Generate token
    let secret = std::env::var("JWT_SECRET")
        .or_else(|_| std::env::var("APP_KEY"))
        .unwrap_or_else(|_| "secret".to_string());
    let token = encode_token(user.id, &user.email, &secret)
        .map_err(|e| AuthError::Internal(format!("Token encoding error: {e}")))?;

    let login_res = LoginResource::make((token, user));
    Ok(ApiResponse::success(login_res))
}
