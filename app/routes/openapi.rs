use utoipa::{Modify, OpenApi};

use crate::features::auth::dto::openapi_responses::{
    ErrorResponse, LoginApiResponse, MessageApiResponse, MessageData, UserApiResponse,
    ValidationErrorResponse,
};
use crate::features::auth::dto::request::{
    LoginPayload, SendOtpPayload, UpdateProfilePayload, VerifyOtpPayload,
};
use crate::features::auth::resources::login_resource::LoginResource;
use crate::features::auth::resources::user_resource::UserResource;
use crate::features::posts::handlers::{CreatePostRequest, ListPostsResponse, PostResponse};

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer,
                    ),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::features::posts::handlers::create_post::create_post,
        crate::features::posts::handlers::get_post::get_post,
        crate::features::posts::handlers::list_posts::list_posts,
        crate::features::auth::handlers::sign_in::sign_in,
        crate::features::auth::handlers::sign_out::sign_out,
        crate::features::auth::handlers::me::me,
        crate::features::auth::handlers::update_profile::update_profile,
        crate::features::auth::handlers::send_otp_email::send_otp_email,
        crate::features::auth::handlers::verify_otp::verify_otp,
    ),
    components(schemas(
        CreatePostRequest,
        PostResponse,
        ListPostsResponse,
        LoginPayload,
        UpdateProfilePayload,
        SendOtpPayload,
        VerifyOtpPayload,
        LoginResource,
        UserResource,
        MessageData,
        MessageApiResponse,
        UserApiResponse,
        LoginApiResponse,
        ErrorResponse,
        ValidationErrorResponse,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "posts", description = "Posts management endpoints"),
        (name = "auth", description = "Authentication and user management endpoints")
    ),
    info(
        title = "Axum Diesel Starter API",
        version = "0.1.0",
        description = "Production-ready Axum + Diesel starter — Feature-First architecture"
    )
)]
pub struct ApiDoc;
