use axum::extract::State;
use axum::Json;
use uuid::Uuid;

use crate::core::exceptions::InfraError;
use crate::core::http::extractors::PathExtractor;
use crate::core::http::resource::JsonResource;
use crate::core::http::state::AppState;
use crate::features::posts::model::PostError;
use crate::features::posts::repository as post_repository;
use crate::features::posts::resources::PostResource;

#[utoipa::path(
    get,
    path = "/api/v1/posts/{id}",
    params(
        ("id" = Uuid, Path, description = "Post UUID"),
    ),
    responses(
        (status = 200, description = "Post found", body = PostResource),
        (status = 404, description = "Post not found"),
    ),
    tag = "posts"
)]
pub async fn get_post(
    State(state): State<AppState>,
    PathExtractor(post_id): PathExtractor<Uuid>,
) -> Result<Json<PostResource>, PostError> {
    let post =
        post_repository::get(&state.pool, post_id)
            .await
            .map_err(|db_error| match db_error {
                InfraError::InternalServerError => PostError::InternalServerError,
                InfraError::NotFound => PostError::NotFound(post_id),
            })?;

    Ok(Json(PostResource::make(post)))
}
