// @generated automatically by Diesel CLI.

diesel::table! {
    use diesel::sql_types::*;
    use crate::core::db::types::MyUuid;

    posts (id) {
        id -> MyUuid,
        title -> Varchar,
        body -> Text,
        published -> Bool,
    }
}
