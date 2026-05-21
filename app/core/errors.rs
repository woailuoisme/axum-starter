use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use deadpool_diesel::InteractError;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::env;
use std::fmt;

#[derive(Debug, Serialize)]
pub enum AppError {
    InternalServerError,
    BodyParsingError(String),
    ValidationError(Map<String, Value>),
    Forbidden(String),
    Unauthorized(String),
    // Extend other business error types here
}

pub fn internal_error<E: fmt::Display>(err: E) -> AppError {
    tracing::error!("Internal error: {}", err);
    AppError::InternalServerError
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        // Whether to include debug stack trace
        let debug = env::var("APP_DEBUG").unwrap_or_default() == "true";
        let (status, code, message, errors_opt, exception) = match self {
            AppError::InternalServerError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                500,
                "Internal Server Error".to_string(),
                None,
                if debug {
                    Some(vec![format!(
                        "{:?}",
                        std::backtrace::Backtrace::force_capture()
                    )])
                } else {
                    None
                },
            ),
            AppError::BodyParsingError(msg) => (StatusCode::BAD_REQUEST, 400, msg, None, None),
            AppError::ValidationError(map) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                422,
                "Validation failed".to_string(),
                Some(json!(map)),
                if debug {
                    Some(vec![format!(
                        "{:?}",
                        std::backtrace::Backtrace::force_capture()
                    )])
                } else {
                    None
                },
            ),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, 403, msg, None, None),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, 401, msg, None, None),
        };

        let mut resp = json!({
            "success": false,
            "code": code,
            "message": message,
        });
        if let Some(errs) = errors_opt {
            resp["errors"] = errs;
        }
        if let Some(exc) = exception {
            resp["exception"] = json!(exc);
        }
        (status, Json(resp)).into_response()
    }
}

// Convert external errors to InfraError (preserve original implementation)
#[derive(Debug, Clone)]
pub enum InfraError {
    InternalServerError,
    NotFound,
}

impl fmt::Display for InfraError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "Not found"),
            Self::InternalServerError => write!(f, "Internal server error"),
        }
    }
}

impl From<diesel::result::Error> for InfraError {
    fn from(error: diesel::result::Error) -> Self {
        match error {
            diesel::result::Error::NotFound => Self::NotFound,
            _ => Self::InternalServerError,
        }
    }
}

impl From<deadpool_diesel::PoolError> for InfraError {
    fn from(_error: deadpool_diesel::PoolError) -> Self {
        Self::InternalServerError
    }
}

impl From<InteractError> for InfraError {
    fn from(_error: InteractError) -> Self {
        Self::InternalServerError
    }
}

pub async fn json_error_middleware(response: Response) -> Response {
    let status = response.status();

    if status.is_client_error() || status.is_server_error() {
        let is_json = response
            .headers()
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|val| val.to_str().ok())
            .is_some_and(|val| val.contains("application/json"));

        if !is_json {
            let (_parts, body) = response.into_parts();

            // Read body bytes up to 10KB to avoid excessive memory usage
            let message = if let Ok(bytes) = axum::body::to_bytes(body, 10 * 1024).await {
                if let Ok(text) = String::from_utf8(bytes.to_vec()) {
                    let trimmed = text.trim();
                    if trimmed.is_empty() {
                        status
                            .canonical_reason()
                            .unwrap_or("Unknown error")
                            .to_string()
                    } else {
                        trimmed.to_string()
                    }
                } else {
                    status
                        .canonical_reason()
                        .unwrap_or("Unknown error")
                        .to_string()
                }
            } else {
                status
                    .canonical_reason()
                    .unwrap_or("Unknown error")
                    .to_string()
            };

            let json_body = json!({
                "success": false,
                "code": status.as_u16(),
                "message": message,
            });

            return (status, Json(json_body)).into_response();
        }
    }

    response
}

#[must_use]
pub fn handle_panic(err: Box<dyn std::any::Any + Send + 'static>) -> Response {
    let message = if let Some(s) = err.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = err.downcast_ref::<String>() {
        s.clone()
    } else {
        "Internal server error (panic)".to_string()
    };

    let json_body = json!({
        "success": false,
        "code": StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
        "message": message,
    });

    (StatusCode::INTERNAL_SERVER_ERROR, Json(json_body)).into_response()
}
