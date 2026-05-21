// app/features/auth/errors.rs
use crate::core::exceptions::InfraError;
use axum::{http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

#[derive(Debug)]
pub enum AuthError {
    InvalidCredentials,
    InvalidOtp,
    ExpiredOtp,
    Unauthorized(String),
    Forbidden(String),
    EmailAlreadyExists,
    InfraError(InfraError),
    Internal(String),
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCredentials => write!(f, "Invalid credentials"),
            Self::InvalidOtp => write!(f, "Invalid OTP"),
            Self::ExpiredOtp => write!(f, "Expired OTP"),
            Self::Unauthorized(msg) => write!(f, "Unauthorized: {msg}"),
            Self::Forbidden(msg) => write!(f, "Forbidden: {msg}"),
            Self::EmailAlreadyExists => write!(f, "Email already exists"),
            Self::InfraError(e) => write!(f, "Database error: {e}"),
            Self::Internal(msg) => write!(f, "Internal error: {msg}"),
        }
    }
}

impl std::error::Error for AuthError {}

impl From<InfraError> for AuthError {
    fn from(err: InfraError) -> Self {
        Self::InfraError(err)
    }
}

impl IntoResponse for AuthError {
    fn into_response(self) -> axum::response::Response {
        let (status, code, message) = match self {
            Self::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                401,
                "Invalid credentials".to_string(),
            ),
            Self::InvalidOtp => (StatusCode::BAD_REQUEST, 400, "Invalid OTP".to_string()),
            Self::ExpiredOtp => (StatusCode::BAD_REQUEST, 400, "OTP has expired".to_string()),
            Self::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, 401, msg),
            Self::Forbidden(msg) => (StatusCode::FORBIDDEN, 403, msg),
            Self::EmailAlreadyExists => (
                StatusCode::UNPROCESSABLE_ENTITY,
                422,
                "Email already exists".to_string(),
            ),
            Self::InfraError(_) | Self::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                500,
                "Internal server error".to_string(),
            ),
        };

        let body = json!({
            "success": false,
            "code": code,
            "message": message
        });

        (status, Json(body)).into_response()
    }
}
