use axum::extract::State;
use axum::Json;
use uuid::Uuid;

use super::PostResponse;
use crate::core::errors::InfraError;
use crate::core::extractors::PathExtractor;
use crate::core::state::AppState;
use crate::features::posts::model::{PostError, PostModel};
use crate::features::posts::repository as post_repository;

pub async fn get_post(
    State(state): State<AppState>,
    PathExtractor(post_id): PathExtractor<Uuid>,
) -> Result<Json<PostResponse>, PostError> {
    let post =
        post_repository::get(&state.pool, post_id)
            .await
            .map_err(|db_error| match db_error {
                InfraError::InternalServerError => PostError::InternalServerError,
                InfraError::NotFound => PostError::NotFound(post_id),
            })?;

    Ok(Json(adapt_post_to_post_response(post)))
}

fn adapt_post_to_post_response(post: PostModel) -> PostResponse {
    PostResponse {
        id: post.id,
        title: post.title,
        body: post.body,
        published: post.published,
    }
}
