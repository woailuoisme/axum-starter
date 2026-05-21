//! 自定义 JSON 提取器
//! 用于提取和反序列化 JSON 请求体，并在解析失败时自动转换为应用统一格式的 `AppError`

use axum::extract::rejection::JsonRejection;
use axum_macros::FromRequest;

use crate::core::exceptions::AppError;

#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(AppError))]
pub struct JsonExtractor<T>(pub T);

impl From<JsonRejection> for AppError {
    fn from(_rejection: JsonRejection) -> Self {
        Self::BodyParsingError("Bad request error".to_string())
    }
}
