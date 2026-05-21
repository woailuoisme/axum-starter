// app/features/auth/middleware/guard.rs
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::jwt::decode_token;
use crate::features::auth::models::User;
use crate::features::auth::repo::find_user_by_id;
use axum::{
    extract::{FromRequestParts, Request, State},
    http::request::Parts,
    middleware::Next,
    response::{IntoResponse, Response},
};

/// Auth middleware that extracts the JWT from the `Authorization` header,
/// validates it and injects the corresponding `User` into request extensions.
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    // Expect header like "Bearer <token>"
    let token_opt = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok().and_then(|s| s.strip_prefix("Bearer ")));

    let jwt_secret = std::env::var("JWT_SECRET")
        .or_else(|_| std::env::var("APP_KEY"))
        .unwrap_or_else(|_| "secret".to_string());

    match token_opt {
        Some(token) => match decode_token(token, &jwt_secret) {
            Ok(claims) => {
                if let Ok(user_id) = uuid::Uuid::parse_str(&claims.sub) {
                    match find_user_by_id(&state.pool, user_id).await {
                        Ok(Some(user)) => {
                            req.extensions_mut().insert(user);
                            next.run(req).await
                        },
                        _ => ApiResponse::<()>::error(401, "User not found", None).into_response(),
                    }
                } else {
                    ApiResponse::<()>::error(401, "Invalid user ID in token", None).into_response()
                }
            },
            Err(_) => ApiResponse::<()>::error(401, "Invalid token", None).into_response(),
        },
        None => ApiResponse::<()>::error(401, "Missing Authorization header", None).into_response(),
    }
}

// Helper extractor to get the authenticated user in handlers
impl<S> FromRequestParts<S> for User
where
    S: Send + Sync,
{
    type Rejection = axum::response::Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts.extensions.get::<User>().cloned().ok_or_else(|| {
            ApiResponse::<()>::error(401, "User not authenticated", None).into_response()
        })
    }
}
