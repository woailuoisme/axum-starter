// app/features/auth/resources/user_resource.rs
use crate::core::http::resource::JsonResource;
use crate::features::auth::models::User;
use chrono::NaiveDateTime;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, Debug, Clone, ToSchema)]
pub struct UserResource {
    pub id: Uuid,
    pub email: String,
    pub created_at: NaiveDateTime,
}

impl JsonResource for UserResource {
    type Source = User;

    fn make(source: Self::Source) -> Self {
        Self {
            id: source.id,
            email: source.email,
            created_at: source.created_at,
        }
    }
}
