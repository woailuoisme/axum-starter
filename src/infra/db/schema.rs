// @generated automatically by Diesel CLI.

diesel::table! {
    use diesel::sql_types::*;
    use crate::infra::db::types::MyUuid;

    posts (id) {
        id -> MyUuid,
        title -> Varchar,
        body -> Text,
        published -> Bool,
    }
}
