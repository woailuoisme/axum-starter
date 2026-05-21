use axum::extract::{Query, State};
use axum::Json;

use super::ListPostsResponse;
use crate::core::http::resource::JsonResource;
use crate::core::http::state::AppState;
use crate::features::posts::model::PostError;
use crate::features::posts::repository::{get_all, PostsFilter};
use crate::features::posts::resources::PostResource;

#[utoipa::path(
    get,
    path = "/api/v1/posts",
    params(
        ("published"      = Option<bool>,   Query, description = "Filter by published status"),
        ("title_contains" = Option<String>, Query, description = "Filter posts whose title contains this string"),
    ),
    responses(
        (status = 200, description = "List of posts", body = ListPostsResponse),
    ),
    tag = "posts"
)]
pub async fn list_posts(
    State(state): State<AppState>,
    Query(params): Query<PostsFilter>,
) -> Result<Json<ListPostsResponse>, PostError> {
    let posts = get_all(&state.pool, params)
        .await
        .map_err(|_| PostError::InternalServerError)?;

    let posts_resource = PostResource::collection(posts);

    Ok(Json(ListPostsResponse {
        posts: posts_resource,
    }))
}
