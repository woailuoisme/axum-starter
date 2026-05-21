//! 应用程序状态容器
//! 定义了贯穿整个 HTTP 请求生命周期的全局 `AppState` 和数据库连接池 `DbPool`

#[derive(Clone)]
pub enum DbPool {
    Postgres(deadpool_diesel::postgres::Pool),
    Sqlite(deadpool_diesel::sqlite::Pool),
}

#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
}
