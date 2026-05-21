#[derive(Clone)]
pub enum DbPool {
    Postgres(deadpool_diesel::postgres::Pool),
    Sqlite(deadpool_diesel::sqlite::Pool),
}

#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
}
