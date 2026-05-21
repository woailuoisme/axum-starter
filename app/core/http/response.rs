//! HTTP 响应结构定义
//! 提供了标准化的统一接口响应格式 `ApiResponse` 以及处理分页数据的 `PaginatedResponse`

use axum::{response::IntoResponse, Json};
use serde::Serialize;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub code: u16,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exception: Option<Vec<String>>, // stack trace when APP_DEBUG=true
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            code: 200,
            message: "Success".to_string(),
            data: Some(data),
            errors: None,
            exception: None,
        }
    }

    pub fn error(code: u16, message: impl Into<String>, errors: Option<serde_json::Value>) -> Self {
        let mut resp = Self {
            success: false,
            code,
            message: message.into(),
            data: None,
            errors,
            exception: None,
        };
        if crate::configs::config().app_debug() {
            resp.exception = Some(vec![format!(
                "{:?}",
                std::backtrace::Backtrace::force_capture()
            )]);
        }
        resp
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> axum::response::Response {
        let status = axum::http::StatusCode::from_u16(self.code)
            .unwrap_or(axum::http::StatusCode::BAD_REQUEST);
        (status, Json(self)).into_response()
    }
}

/* Pagination structures */
#[derive(Serialize)]
pub struct PaginationMeta {
    pub current_page: u32,
    pub per_page: u32,
    pub last_page: u32,
    pub has_more: bool,
    pub total: u64,
    pub from: u64,
    pub to: u64,
}

#[derive(Serialize)]
pub struct PaginatedResponse<T> {
    pub success: bool,
    pub code: u16,
    pub message: String,
    pub data: PaginatedData<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exception: Option<Vec<String>>,
}

#[derive(Serialize)]
pub struct PaginatedData<T> {
    pub items: Vec<T>,
    pub meta: PaginationMeta,
}

impl<T: Serialize> PaginatedResponse<T> {
    #[must_use]
    pub fn new(items: Vec<T>, meta: PaginationMeta) -> Self {
        Self {
            success: true,
            code: 200,
            message: "success".to_string(),
            data: PaginatedData { items, meta },
            exception: None,
        }
    }
}
