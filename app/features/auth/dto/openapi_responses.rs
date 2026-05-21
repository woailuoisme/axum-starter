// app/features/auth/dto/openapi_responses.rs
use crate::features::auth::resources::login_resource::LoginResource;
use crate::features::auth::resources::user_resource::UserResource;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct MessageData {
    pub message: String,
}

#[derive(Serialize, ToSchema)]
pub struct MessageApiResponse {
    pub success: bool,
    pub code: u16,
    pub message: String,
    pub data: MessageData,
}

#[derive(Serialize, ToSchema)]
pub struct UserApiResponse {
    pub success: bool,
    pub code: u16,
    pub message: String,
    pub data: UserResource,
}

#[derive(Serialize, ToSchema)]
pub struct LoginApiResponse {
    pub success: bool,
    pub code: u16,
    pub message: String,
    pub data: LoginResource,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorResponse {
    pub success: bool,
    pub code: u16,
    pub message: String,
}

#[derive(Serialize, ToSchema)]
pub struct ValidationErrorResponse {
    pub success: bool,
    pub code: u16,
    pub message: String,
    pub errors: std::collections::HashMap<String, Vec<String>>,
}
