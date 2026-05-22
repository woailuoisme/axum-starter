//! HTTP 请求验证和反序列化处理
//! 包含了 `ValidateRequest` 特征以及 `FormRequest` 提取器，提供了从请求体自动反序列化、基于请求上下文鉴权检查和数据校验的功能

// app/core/request.rs
use crate::core::exceptions::AppError;
use axum::{
    extract::{FromRequest, Request},
    http::Extensions,
    Json,
};
use validator::Validate;

/// Trait to be implemented by request payloads that need validation and authorization.
pub trait ValidateRequest: serde::de::DeserializeOwned + Validate {
    /// Authorization check logic for the request.
    /// Access to the request extensions is provided to retrieve the current authenticated user (if any).
    fn authorize(&self, _extensions: &Extensions) -> bool {
        true
    }
}

/// Extractor that automatically parses JSON, validates fields using the `validator` crate,
/// and checks request authorization.
pub struct FormRequest<T>(pub T);

impl<S, T> FromRequest<S> for FormRequest<T>
where
    S: Send + Sync,
    T: ValidateRequest + 'static,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        // 1. Parse the body as JSON
        let (parts, body) = req.into_parts();

        // We have to extract Json from a Request, so we reconstruct it.
        // Wait, axum Json from_request requires Request.
        // If we want extensions, we should extract them from parts.
        // Let's just clone extensions or extract them.
        let extensions = parts.extensions.clone();

        let req = Request::from_parts(parts, body);
        let Json(payload) = Json::<T>::from_request(req, state)
            .await
            .map_err(|e| AppError::BodyParsingError(format!("Bad request error: {e}")))?;

        // 2. Authorize the request
        if !payload.authorize(&extensions) {
            return Err(AppError::Forbidden(
                "This action is unauthorized.".to_string(),
            ));
        }

        // 4. Validate fields
        payload.validate().map_err(|e| {
            let errors = e
                .field_errors()
                .into_iter()
                .map(|(field, field_errors)| {
                    let messages: Vec<String> = field_errors
                        .iter()
                        .map(|fe| {
                            fe.message
                                .as_deref()
                                .unwrap_or("The field is invalid.")
                                .to_string()
                        })
                        .collect();
                    (field.to_string(), serde_json::json!(messages))
                })
                .collect();
            AppError::ValidationError(errors)
        })?;

        Ok(FormRequest(payload))
    }
}
