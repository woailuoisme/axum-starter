// app/features/auth/resources/login_resource.rs
use crate::core::http::resource::JsonResource;
use crate::features::auth::models::User;
use crate::features::auth::resources::user_resource::UserResource;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, Debug, Clone, ToSchema)]
pub struct LoginResource {
    pub token: String,
    pub user: UserResource,
}

impl JsonResource for LoginResource {
    type Source = (String, User);

    fn make(source: Self::Source) -> Self {
        Self {
            token: source.0,
            user: UserResource::make(source.1),
        }
    }
}
