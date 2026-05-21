use diesel::backend::Backend;
use diesel::deserialize::{self, FromSql};
use diesel::pg::Pg;
use diesel::serialize::{self, Output, ToSql};
use diesel::sql_types::SqlType;
use diesel::sqlite::Sqlite;
use diesel::{AsExpression, FromSqlRow};
use uuid::Uuid;

use diesel::query_builder::QueryId;

#[derive(SqlType, QueryId)]
#[diesel(postgres_type(name = "uuid"))]
#[diesel(sqlite_type(name = "Text"))]
pub struct MyUuid;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    AsExpression,
    FromSqlRow,
    serde::Serialize,
    serde::Deserialize,
)]
#[diesel(sql_type = MyUuid)]
pub struct CustomUuid(pub Uuid);

impl FromSql<MyUuid, Pg> for CustomUuid {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        let uuid = <Uuid as FromSql<diesel::sql_types::Uuid, Pg>>::from_sql(bytes)?;
        Ok(CustomUuid(uuid))
    }
}

impl ToSql<MyUuid, Pg> for CustomUuid {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        <Uuid as ToSql<diesel::sql_types::Uuid, Pg>>::to_sql(&self.0, out)
    }
}

impl FromSql<MyUuid, Sqlite> for CustomUuid {
    fn from_sql(bytes: <Sqlite as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        let s = <String as FromSql<diesel::sql_types::Text, Sqlite>>::from_sql(bytes)?;
        let uuid = Uuid::parse_str(&s)?;
        Ok(CustomUuid(uuid))
    }
}

impl ToSql<MyUuid, Sqlite> for CustomUuid {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Sqlite>) -> serialize::Result {
        out.set_value(self.0.to_string());
        Ok(serialize::IsNull::No)
    }
}

impl From<Uuid> for CustomUuid {
    fn from(uuid: Uuid) -> Self {
        CustomUuid(uuid)
    }
}

impl From<CustomUuid> for Uuid {
    fn from(custom: CustomUuid) -> Self {
        custom.0
    }
}
