use axum::extract::State;
use axum::Json;

use super::CreatePostRequest;
use crate::core::http::request::FormRequest;
use crate::core::http::resource::JsonResource;
use crate::core::http::state::AppState;
use crate::features::posts::model::PostError;
use crate::features::posts::repository as post_repository;
use crate::features::posts::resources::PostResource;

#[utoipa::path(
    post,
    path = "/api/v1/posts",
    request_body = CreatePostRequest,
    responses(
        (status = 200, description = "Post created successfully", body = PostResource),
        (status = 400, description = "Bad request — missing or invalid fields"),
    ),
    tag = "posts"
)]
pub async fn create_post(
    State(state): State<AppState>,
    FormRequest(new_post): FormRequest<CreatePostRequest>,
) -> Result<Json<PostResource>, PostError> {
    let new_post_db = post_repository::NewPostDb {
        title: new_post.title,
        body: new_post.body,
        published: false,
    };

    let created_post = post_repository::insert(&state.pool, new_post_db)
        .await
        .map_err(PostError::InfraError)?;

    Ok(Json(PostResource::make(created_post)))
}
