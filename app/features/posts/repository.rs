use diesel::{
    ExpressionMethods, Insertable, PgTextExpressionMethods, QueryDsl, Queryable, RunQueryDsl,
    Selectable, SelectableHelper, TextExpressionMethods,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::model::PostModel;
use crate::core::database::schema::posts;
use crate::core::database::types::CustomUuid;
use crate::core::exceptions::InfraError;
use crate::core::http::state::DbPool;

#[derive(Serialize, Queryable, Selectable)]
#[diesel(table_name = posts)]
pub struct PostDb {
    pub id: CustomUuid,
    pub title: String,
    pub body: String,
    pub published: bool,
}

#[derive(Deserialize, Insertable)]
#[diesel(table_name = posts)]
pub struct NewPostDb {
    pub title: String,
    pub body: String,
    pub published: bool,
}

#[derive(Insertable)]
#[diesel(table_name = posts)]
pub struct InsertPostDb {
    pub id: CustomUuid,
    pub title: String,
    pub body: String,
    pub published: bool,
}

#[derive(Deserialize)]
pub struct PostsFilter {
    pub published: Option<bool>,
    pub title_contains: Option<String>,
}

pub async fn insert(pool: &DbPool, new_post: NewPostDb) -> Result<PostModel, InfraError> {
    let id = Uuid::new_v4();
    let insert_post = InsertPostDb {
        id: CustomUuid(id),
        title: new_post.title,
        body: new_post.body,
        published: new_post.published,
    };

    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(|conn| {
                    diesel::insert_into(posts::table)
                        .values(insert_post)
                        .returning(PostDb::as_returning())
                        .get_result(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from)?;
            Ok(adapt_post_db_to_post(res))
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let id_val = insert_post.id;
            let title_val = insert_post.title.clone();
            let body_val = insert_post.body.clone();
            let published_val = insert_post.published;
            conn.interact(|conn| {
                diesel::insert_into(posts::table)
                    .values(insert_post)
                    .execute(conn)
            })
            .await
            .map_err(InfraError::from)?
            .map_err(InfraError::from)?;
            Ok(PostModel {
                id: id_val.0,
                title: title_val,
                body: body_val,
                published: published_val,
            })
        },
    }
}

pub async fn get(pool: &DbPool, id: Uuid) -> Result<PostModel, InfraError> {
    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    posts::table
                        .filter(posts::id.eq(CustomUuid(id)))
                        .select(PostDb::as_select())
                        .get_result(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from)?;
            Ok(adapt_post_db_to_post(res))
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    posts::table
                        .filter(posts::id.eq(CustomUuid(id)))
                        .select(PostDb::as_select())
                        .get_result(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from)?;
            Ok(adapt_post_db_to_post(res))
        },
    }
}

pub async fn get_all(pool: &DbPool, filter: PostsFilter) -> Result<Vec<PostModel>, InfraError> {
    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    let mut query = posts::table.into_boxed::<diesel::pg::Pg>();

                    if let Some(published) = filter.published {
                        query = query.filter(posts::published.eq(published));
                    }

                    if let Some(title_contains) = filter.title_contains {
                        query = query.filter(posts::title.ilike(format!("%{title_contains}%")));
                    }

                    query.select(PostDb::as_select()).load::<PostDb>(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from)?;
            let posts: Vec<PostModel> = res.into_iter().map(adapt_post_db_to_post).collect();
            Ok(posts)
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    let mut query = posts::table.into_boxed::<diesel::sqlite::Sqlite>();

                    if let Some(published) = filter.published {
                        query = query.filter(posts::published.eq(published));
                    }

                    if let Some(title_contains) = filter.title_contains {
                        query = query.filter(posts::title.like(format!("%{title_contains}%")));
                    }

                    query.select(PostDb::as_select()).load::<PostDb>(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from)?;
            let posts: Vec<PostModel> = res.into_iter().map(adapt_post_db_to_post).collect();
            Ok(posts)
        },
    }
}

fn adapt_post_db_to_post(post_db: PostDb) -> PostModel {
    PostModel {
        id: post_db.id.0,
        title: post_db.title,
        body: post_db.body,
        published: post_db.published,
    }
}
