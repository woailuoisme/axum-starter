// app/core/request.rs
use crate::core::errors::AppError;
use crate::features::auth::models::User;
use axum::{
    extract::{FromRequest, Request},
    Json,
};
use validator::Validate;

/// Trait to be implemented by request payloads that need validation and authorization.
pub trait ValidateRequest: serde::de::DeserializeOwned + Validate {
    /// Authorization check logic for the request.
    /// Access to the current authenticated user (if any) is provided.
    fn authorize(&self, _user: Option<&User>) -> bool {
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
        // 1. Retrieve the authenticated user from request extensions (injected by Auth middleware)
        let user = req.extensions().get::<User>().cloned();

        // 2. Parse the body as JSON
        let Json(payload) = Json::<T>::from_request(req, state)
            .await
            .map_err(|e| AppError::BodyParsingError(format!("Bad request error: {e}")))?;

        // 3. Authorize the request
        if !payload.authorize(user.as_ref()) {
            return Err(AppError::Forbidden(
                "This action is unauthorized.".to_string(),
            ));
        }

        // 4. Validate fields
        payload.validate().map_err(|e| {
            let mut errors = serde_json::Map::new();
            for (field, field_errors) in e.field_errors() {
                let messages: Vec<serde_json::Value> = field_errors
                    .iter()
                    .map(|fe| {
                        let msg = fe.message.as_deref().unwrap_or("The field is invalid.");
                        serde_json::json!(msg)
                    })
                    .collect();
                errors.insert(field.to_string(), serde_json::json!(messages));
            }
            AppError::ValidationError(errors)
        })?;

        Ok(FormRequest(payload))
    }
}
