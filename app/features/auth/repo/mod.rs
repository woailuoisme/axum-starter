// app/features/auth/repo/mod.rs
use crate::core::database::schema::{otps, users};
use crate::core::database::types::CustomUuid;
use crate::core::exceptions::InfraError;
use crate::core::http::state::DbPool;
use crate::features::auth::models::User;
use chrono::NaiveDateTime;
use diesel::{
    ExpressionMethods, Insertable, QueryDsl, Queryable, RunQueryDsl, Selectable, SelectableHelper,
};
use uuid::Uuid;

#[derive(Queryable, Selectable)]
#[diesel(table_name = users)]
pub struct UserDb {
    pub id: CustomUuid,
    pub email: String,
    pub password_hash: String,
    pub created_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct InsertUserDb {
    pub id: CustomUuid,
    pub email: String,
    pub password_hash: String,
    pub created_at: NaiveDateTime,
}

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = otps)]
pub struct OtpDb {
    pub email: String,
    pub code: String,
    pub expires_at: NaiveDateTime,
}

pub async fn find_user_by_email(pool: &DbPool, email: &str) -> Result<Option<User>, InfraError> {
    let email = email.to_string();
    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    users::table
                        .filter(users::email.eq(email))
                        .select(UserDb::as_select())
                        .first::<UserDb>(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from);

            match res {
                Ok(user_db) => Ok(Some(adapt_user_db(user_db))),
                Err(InfraError::NotFound) => Ok(None),
                Err(e) => Err(e),
            }
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    users::table
                        .filter(users::email.eq(email))
                        .select(UserDb::as_select())
                        .first::<UserDb>(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from);

            match res {
                Ok(user_db) => Ok(Some(adapt_user_db(user_db))),
                Err(InfraError::NotFound) => Ok(None),
                Err(e) => Err(e),
            }
        },
    }
}

pub async fn find_user_by_id(pool: &DbPool, id: Uuid) -> Result<Option<User>, InfraError> {
    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    users::table
                        .filter(users::id.eq(CustomUuid(id)))
                        .select(UserDb::as_select())
                        .first::<UserDb>(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from);

            match res {
                Ok(user_db) => Ok(Some(adapt_user_db(user_db))),
                Err(InfraError::NotFound) => Ok(None),
                Err(e) => Err(e),
            }
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    users::table
                        .filter(users::id.eq(CustomUuid(id)))
                        .select(UserDb::as_select())
                        .first::<UserDb>(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from);

            match res {
                Ok(user_db) => Ok(Some(adapt_user_db(user_db))),
                Err(InfraError::NotFound) => Ok(None),
                Err(e) => Err(e),
            }
        },
    }
}

pub async fn create_user(
    pool: &DbPool,
    email: &str,
    password_hash: &str,
) -> Result<User, InfraError> {
    let id = Uuid::new_v4();
    let insert_user = InsertUserDb {
        id: CustomUuid(id),
        email: email.to_string(),
        password_hash: password_hash.to_string(),
        created_at: chrono::Utc::now().naive_utc(),
    };

    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(|conn| {
                    diesel::insert_into(users::table)
                        .values(insert_user)
                        .returning(UserDb::as_returning())
                        .get_result(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from)?;
            Ok(adapt_user_db(res))
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let id_val = insert_user.id;
            let email_val = insert_user.email.clone();
            let password_hash_val = insert_user.password_hash.clone();
            let created_at_val = insert_user.created_at;
            conn.interact(|conn| {
                diesel::insert_into(users::table)
                    .values(insert_user)
                    .execute(conn)
            })
            .await
            .map_err(InfraError::from)?
            .map_err(InfraError::from)?;
            Ok(User {
                id: id_val.0,
                email: email_val,
                password_hash: password_hash_val,
                created_at: created_at_val,
            })
        },
    }
}

pub async fn update_user(pool: &DbPool, user: &User) -> Result<User, InfraError> {
    let id = CustomUuid(user.id);
    let email = user.email.clone();
    let password_hash = user.password_hash.clone();

    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    diesel::update(users::table.filter(users::id.eq(id)))
                        .set((
                            users::email.eq(email),
                            users::password_hash.eq(password_hash),
                        ))
                        .returning(UserDb::as_returning())
                        .get_result(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from)?;
            Ok(adapt_user_db(res))
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let updated_user = user.clone();
            conn.interact(move |conn| {
                diesel::update(users::table.filter(users::id.eq(id)))
                    .set((
                        users::email.eq(email),
                        users::password_hash.eq(password_hash),
                    ))
                    .execute(conn)
            })
            .await
            .map_err(InfraError::from)?
            .map_err(InfraError::from)?;
            Ok(updated_user)
        },
    }
}

pub async fn save_otp(
    pool: &DbPool,
    email: &str,
    code: &str,
    expires_at: NaiveDateTime,
) -> Result<(), InfraError> {
    let email_str1 = email.to_string();
    let email_str2 = email.to_string();
    let code_str1 = code.to_string();
    let code_str2 = code.to_string();

    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            conn.interact(move |conn| {
                let insert_otp = OtpDb {
                    email: email_str1,
                    code: code_str1,
                    expires_at,
                };
                diesel::insert_into(otps::table)
                    .values(insert_otp)
                    .on_conflict(otps::email)
                    .do_update()
                    .set((otps::code.eq(code_str2), otps::expires_at.eq(expires_at)))
                    .execute(conn)
            })
            .await
            .map_err(InfraError::from)?
            .map_err(InfraError::from)?;
            Ok(())
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            conn.interact(move |conn| {
                let insert_otp = OtpDb {
                    email: email_str2,
                    code: code_str2,
                    expires_at,
                };
                diesel::insert_into(otps::table)
                    .values(insert_otp)
                    .on_conflict(otps::email)
                    .do_update()
                    .set((otps::code.eq(code_str1), otps::expires_at.eq(expires_at)))
                    .execute(conn)
            })
            .await
            .map_err(InfraError::from)?
            .map_err(InfraError::from)?;
            Ok(())
        },
    }
}

pub async fn find_otp(pool: &DbPool, email: &str) -> Result<Option<OtpDb>, InfraError> {
    let email = email.to_string();
    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    otps::table
                        .filter(otps::email.eq(email))
                        .select(OtpDb::as_select())
                        .first::<OtpDb>(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from);

            match res {
                Ok(otp_db) => Ok(Some(otp_db)),
                Err(InfraError::NotFound) => Ok(None),
                Err(e) => Err(e),
            }
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            let res = conn
                .interact(move |conn| {
                    otps::table
                        .filter(otps::email.eq(email))
                        .select(OtpDb::as_select())
                        .first::<OtpDb>(conn)
                })
                .await
                .map_err(InfraError::from)?
                .map_err(InfraError::from);

            match res {
                Ok(otp_db) => Ok(Some(otp_db)),
                Err(InfraError::NotFound) => Ok(None),
                Err(e) => Err(e),
            }
        },
    }
}

pub async fn delete_otp(pool: &DbPool, email: &str) -> Result<(), InfraError> {
    let email = email.to_string();
    match pool {
        DbPool::Postgres(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            conn.interact(move |conn| {
                diesel::delete(otps::table.filter(otps::email.eq(email))).execute(conn)
            })
            .await
            .map_err(InfraError::from)?
            .map_err(InfraError::from)?;
            Ok(())
        },
        DbPool::Sqlite(p) => {
            let conn = p.get().await.map_err(InfraError::from)?;
            conn.interact(move |conn| {
                diesel::delete(otps::table.filter(otps::email.eq(email))).execute(conn)
            })
            .await
            .map_err(InfraError::from)?
            .map_err(InfraError::from)?;
            Ok(())
        },
    }
}

fn adapt_user_db(user_db: UserDb) -> User {
    User {
        id: user_db.id.0,
        email: user_db.email,
        password_hash: user_db.password_hash,
        created_at: user_db.created_at,
    }
}
