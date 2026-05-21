// app/features/auth/handlers/send_otp_email.rs
use crate::core::http::request::FormRequest;
use crate::core::http::response::ApiResponse;
use crate::core::http::state::AppState;
use crate::core::mail::{Mail, MailMessage};
use crate::features::auth::dto::openapi_responses::{
    ErrorResponse, MessageApiResponse, ValidationErrorResponse,
};
use crate::features::auth::dto::request::SendOtpPayload;
use crate::features::auth::errors::AuthError;
use crate::features::auth::repo::save_otp;
use axum::{extract::State, response::IntoResponse};
use rand::RngExt;

/// POST /auth/send-otp-email
#[utoipa::path(
    post,
    path = "/api/v1/auth/send-otp-email",
    request_body = SendOtpPayload,
    responses(
        (status = 200, description = "OTP sent successfully", body = MessageApiResponse),
        (status = 422, description = "Validation error", body = ValidationErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "auth"
)]
pub async fn send_otp_email(
    State(state): State<AppState>,
    FormRequest(payload): FormRequest<SendOtpPayload>,
) -> Result<impl IntoResponse, AuthError> {
    // Generate a 6-digit OTP
    let code = {
        let mut rng = rand::rng();
        format!("{:06}", rng.random_range(100_000..1_000_000))
    };

    // Save to database with 5 minutes expiration
    let expires_at = chrono::Utc::now().naive_utc() + chrono::Duration::minutes(5);
    save_otp(&state.pool, &payload.email, &code, expires_at).await?;

    tracing::info!("Generated OTP {} for email {}", code, payload.email);

    Mail::send(MailMessage::new(
        payload.email.clone(),
        "Your OTP Code",
        format!("Your OTP code is: {code}. It will expire in 5 minutes."),
    ))
    .await
    .map_err(|e| AuthError::Internal(format!("Email send failed: {e}")))?;

    Ok(ApiResponse::success(
        serde_json::json!({ "message": "OTP sent successfully" }),
    ))
}
