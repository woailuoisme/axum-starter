use axum::extract::rejection::JsonRejection;
use axum_macros::FromRequest;

use crate::core::errors::AppError;

#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(AppError))]
pub struct JsonExtractor<T>(pub T);

impl From<JsonRejection> for AppError {
    fn from(_rejection: JsonRejection) -> Self {
        Self::BodyParsingError("Bad request error".to_string())
    }
}
