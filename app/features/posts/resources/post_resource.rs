// app/features/posts/resources/post_resource.rs
use crate::core::http::resource::JsonResource;
use crate::features::posts::model::PostModel;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub struct PostResource {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub published: bool,
}

impl JsonResource for PostResource {
    type Source = PostModel;

    fn make(source: Self::Source) -> Self {
        Self {
            id: source.id,
            title: source.title,
            body: source.body,
            published: source.published,
        }
    }
}
