// app/features/auth/handlers/update_profile.rs
use crate::core::request::FormRequest;
use crate::core::resource::JsonResource;
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::dto::openapi_responses::{
    ErrorResponse, UserApiResponse, ValidationErrorResponse,
};
use crate::features::auth::dto::request::UpdateProfilePayload;
use crate::features::auth::errors::AuthError;
use crate::features::auth::models::User;
use crate::features::auth::repo::{find_user_by_email, update_user};
use crate::features::auth::resources::user_resource::UserResource;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use axum::{extract::State, response::IntoResponse};

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AuthError::Internal(format!("Password hashing failed: {e}")))
}

/// PATCH /auth/update-profile
#[utoipa::path(
    patch,
    path = "/api/v1/auth/update-profile",
    request_body = UpdateProfilePayload,
    responses(
        (status = 200, description = "Profile updated successfully", body = UserApiResponse),
        (status = 401, description = "Unauthorized - missing or invalid token", body = ErrorResponse),
        (status = 422, description = "Validation error or email already exists", body = ValidationErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    ),
    tag = "auth",
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update_profile(
    State(state): State<AppState>,
    user: User,
    FormRequest(payload): FormRequest<UpdateProfilePayload>,
) -> Result<impl IntoResponse, AuthError> {
    let mut updated_user = user.clone();

    if let Some(ref email) = payload.email {
        if email != &user.email {
            if let Some(other_user) = find_user_by_email(&state.pool, email).await? {
                if other_user.id != user.id {
                    return Err(AuthError::EmailAlreadyExists);
                }
            }
            updated_user.email = email.clone();
        }
    }

    if let Some(ref password) = payload.password {
        let password_hash = hash_password(password)?;
        updated_user.password_hash = password_hash;
    }

    let saved_user = update_user(&state.pool, &updated_user).await?;
    let user_res = UserResource::make(saved_user);
    Ok(ApiResponse::success(user_res))
}
