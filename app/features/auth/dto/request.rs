// app/features/auth/dto/request.rs
use crate::core::http::request::ValidateRequest;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct LoginPayload {
    #[validate(email(message = "The email must be a valid email address."))]
    pub email: String,
    #[validate(length(min = 6, message = "The password must be at least 6 characters."))]
    pub password: String,
}

impl ValidateRequest for LoginPayload {}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct UpdateProfilePayload {
    #[validate(email(message = "The email must be a valid email address."))]
    pub email: Option<String>,
    #[validate(length(min = 6, message = "The password must be at least 6 characters."))]
    pub password: Option<String>,
}

impl ValidateRequest for UpdateProfilePayload {}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct SendOtpPayload {
    #[validate(email(message = "The email must be a valid email address."))]
    pub email: String,
}

impl ValidateRequest for SendOtpPayload {}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct VerifyOtpPayload {
    #[validate(email(message = "The email must be a valid email address."))]
    pub email: String,
    #[validate(length(
        min = 4,
        max = 8,
        message = "The OTP code must be between 4 and 8 characters."
    ))]
    pub otp: String,
}

impl ValidateRequest for VerifyOtpPayload {}
