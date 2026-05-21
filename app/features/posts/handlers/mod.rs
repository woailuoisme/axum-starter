use crate::core::http::request::ValidateRequest;
use crate::features::posts::resources::PostResource;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

pub use create_post::create_post;
pub use get_post::get_post;
pub use list_posts::list_posts;

pub(crate) mod create_post;
pub(crate) mod get_post;
pub(crate) mod list_posts;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema, Validate)]
pub struct CreatePostRequest {
    #[validate(length(min = 1, message = "The title must not be empty."))]
    pub title: String,
    #[validate(length(min = 1, message = "The body must not be empty."))]
    pub body: String,
}

impl ValidateRequest for CreatePostRequest {}

pub type PostResponse = PostResource;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub struct ListPostsResponse {
    pub posts: Vec<PostResource>,
}
