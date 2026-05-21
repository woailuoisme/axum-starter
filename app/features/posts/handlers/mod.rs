use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub use create_post::create_post;
pub use get_post::get_post;
pub use list_posts::list_posts;

mod create_post;
mod get_post;
mod list_posts;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreatePostRequest {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PostResponse {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub published: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListPostsResponse {
    pub posts: Vec<PostResponse>,
}
