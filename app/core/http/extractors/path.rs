//! 自定义 URL 路径参数提取器
//! 用于提取路径参数，并在解析失败时自动转换为应用统一格式的 `AppError`

use axum::extract::rejection::PathRejection;
use axum_macros::FromRequestParts;

use crate::core::exceptions::AppError;

#[derive(FromRequestParts, Debug)]
#[from_request(via(axum::extract::Path), rejection(AppError))]
pub struct PathExtractor<T>(pub T);

impl From<PathRejection> for AppError {
    fn from(rejection: PathRejection) -> Self {
        Self::BodyParsingError(rejection.to_string())
    }
}
