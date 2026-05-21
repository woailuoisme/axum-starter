// @generated automatically by Diesel CLI.

diesel::table! {
    use diesel::sql_types::*;
    use crate::core::database::types::MyUuid;

    posts (id) {
        id -> MyUuid,
        title -> Varchar,
        body -> Text,
        published -> Bool,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use crate::core::database::types::MyUuid;

    users (id) {
        id -> MyUuid,
        email -> Varchar,
        password_hash -> Varchar,
        created_at -> Timestamp,
    }
}

diesel::table! {
    use diesel::sql_types::*;

    otps (email) {
        email -> Varchar,
        code -> Varchar,
        expires_at -> Timestamp,
    }
}

diesel::allow_tables_to_appear_in_same_query!(posts, users, otps,);
