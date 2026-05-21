// app/features/auth/handlers/send_otp_email.rs
use crate::core::request::FormRequest;
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::dto::openapi_responses::{
    ErrorResponse, MessageApiResponse, ValidationErrorResponse,
};
use crate::features::auth::dto::request::SendOtpPayload;
use crate::features::auth::errors::AuthError;
use crate::features::auth::repo::save_otp;
use axum::{extract::State, response::IntoResponse};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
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

    // Try to send email via SMTP if configured
    let mail_host = std::env::var("MAIL_HOST")
        .or_else(|_| std::env::var("SMTP_HOST"))
        .ok()
        .filter(|s| s != "null" && !s.is_empty());

    let mail_user = std::env::var("MAIL_USERNAME")
        .or_else(|_| std::env::var("SMTP_USERNAME"))
        .ok()
        .filter(|s| s != "null" && !s.is_empty());

    let mail_pass = std::env::var("MAIL_PASSWORD")
        .or_else(|_| std::env::var("SMTP_PASSWORD"))
        .ok()
        .filter(|s| s != "null" && !s.is_empty());

    let mail_from = std::env::var("MAIL_FROM_ADDRESS")
        .or_else(|_| std::env::var("MAIL_FROM"))
        .unwrap_or_else(|_| "noreply@example.com".to_string());

    if let (Some(host), Some(user), Some(pass)) = (mail_host, mail_user, mail_pass) {
        let port = std::env::var("MAIL_PORT")
            .or_else(|_| std::env::var("SMTP_PORT"))
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(587);

        let to_email = payload.email.clone();
        let code_clone = code.clone();
        let email_msg = Message::builder()
            .from(
                mail_from
                    .parse()
                    .map_err(|e| AuthError::Internal(format!("Invalid MAIL_FROM: {e}")))?,
            )
            .to(to_email
                .parse()
                .map_err(|e| AuthError::Internal(format!("Invalid recipient: {e}")))?)
            .subject("Your OTP Code")
            .body(format!(
                "Your OTP code is: {code_clone}. It will expire in 5 minutes."
            ))
            .map_err(|e| AuthError::Internal(format!("Email building failed: {e}")))?;

        let creds = Credentials::new(user, pass);
        let mailer = SmtpTransport::starttls_relay(&host)
            .map_err(|e| AuthError::Internal(format!("SMTP relay creation failed: {e}")))?
            .port(port)
            .credentials(creds)
            .build();

        tokio::task::spawn_blocking(move || mailer.send(&email_msg))
            .await
            .map_err(|e| AuthError::Internal(format!("Tokio join error: {e}")))?
            .map_err(|e| AuthError::Internal(format!("Email send failed: {e}")))?;
    }

    Ok(ApiResponse::success(
        serde_json::json!({ "message": "OTP sent successfully" }),
    ))
}
