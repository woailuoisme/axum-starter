use axum::extract::{Query, State};
use axum::Json;

use super::{ListPostsResponse, PostResponse};
use crate::core::state::AppState;
use crate::features::posts::model::{PostError, PostModel};
use crate::features::posts::repository::{get_all, PostsFilter};

pub async fn list_posts(
    State(state): State<AppState>,
    Query(params): Query<PostsFilter>,
) -> Result<Json<ListPostsResponse>, PostError> {
    let posts = get_all(&state.pool, params)
        .await
        .map_err(|_| PostError::InternalServerError)?;

    Ok(Json(adapt_posts_to_list_posts_response(posts)))
}

fn adapt_post_to_post_response(post: PostModel) -> PostResponse {
    PostResponse {
        id: post.id,
        title: post.title,
        body: post.body,
        published: post.published,
    }
}

fn adapt_posts_to_list_posts_response(posts: Vec<PostModel>) -> ListPostsResponse {
    let posts_response: Vec<PostResponse> =
        posts.into_iter().map(adapt_post_to_post_response).collect();

    ListPostsResponse {
        posts: posts_response,
    }
}
