use diesel::prelude::*;
use diesel::pg::PgConnection;
use std::error::Error;

use crate::remote::RemoteConfig;
use crate::queries;

pub struct DbClient {
    pub conn: PgConnection,
}

impl DbClient {
    pub fn new(remote: &RemoteConfig, password: &str) -> Self {
        let database_url = format!(
            "postgres://{}:{}@{}:{}/{}",
            remote.user,
            password,
            remote.host,
            remote.port,
            remote.database
        );
        let conn = PgConnection::establish(&database_url)
            .expect("Error connecting to database");
        DbClient { conn }
    }
}

#[derive(QueryableByName, Debug, Clone)]
pub struct LongRunningTransaction {
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub datname: String,
    #[diesel(sql_type = diesel::sql_types::Integer)]
    pub pid: i32,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub usename: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub state: String,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Integer>)]
    pub backend_xmin: Option<i32>,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Timestamptz>)]
    pub xact_start: Option<chrono::NaiveDateTime>,
}

impl DbClient {
    pub fn long_running_transactions(&mut self) -> Result<Vec<LongRunningTransaction>, Box<dyn Error>> {
        use diesel::sql_query;
        let results = sql_query(queries::LONG_RUNNING_TRANSACTIONS).load::<LongRunningTransaction>(&mut self.conn)?;
        Ok(results)
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredefinedQuery {
    LockInfo,
    TableBloat,
    ActiveConnections,
    DatabaseSizes,
    LongRunningTransactions,
}

impl PredefinedQuery {
    pub fn all() -> &'static [PredefinedQuery] {
        use PredefinedQuery::*;
        static ALL: [PredefinedQuery; 5] = [LockInfo, TableBloat, ActiveConnections, DatabaseSizes, LongRunningTransactions];
        &ALL
    }
}

impl LongRunningTransaction {
    pub const HEADERS: [&'static str; 6] = [
        "datname", "pid", "usename", "state", "backend_xmin", "xact_start"
    ];
}

#[derive(QueryableByName, Debug, Clone)]
pub struct LockInfo {
    #[diesel(sql_type = diesel::sql_types::Integer)]
    pub pid: i32,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub age: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub usename: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub query: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub mode: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub locktype: String,
    #[diesel(sql_type = diesel::sql_types::Bool)]
    pub granted: bool,
}

impl LockInfo {
    pub const HEADERS: [&'static str; 7] = [
        "pid", "age", "usename", "query", "mode", "locktype", "granted"
    ];
}

#[derive(QueryableByName, Debug, Clone)]
pub struct TableBloat {
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub current_database: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub schemaname: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub tablename: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub tbloat: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub wastedbytes: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub iname: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub ibloat: String,
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    pub wastedibytes: i64,
}

impl TableBloat {
    pub const HEADERS: [&'static str; 8] = [
        "Database", "Schema", "Table", "Table Bloat", "Wasted Bytes", "Index", "Index Bloat", "Wasted Index Bytes"
    ];
}

#[derive(QueryableByName, Debug, Clone)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct ActiveConnection {
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
    pub datname: Option<String>,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
    pub usename: Option<String>,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
    pub client_addr: Option<String>,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
    pub application_name: Option<String>,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
    pub state: Option<String>,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Timestamptz>)]
    pub query_start: Option<chrono::NaiveDateTime>,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
    pub query: Option<String>,
}

impl ActiveConnection {
    pub const HEADERS: [&'static str; 7] = [
        "datname", "usename", "client_addr", "application_name", "state", "query_start", "query"
    ];
}

#[derive(QueryableByName, Debug, Clone)]
pub struct DatabaseSize {
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub datname: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub size: String,
}

impl DatabaseSize {
    pub const HEADERS: [&'static str; 2] = [
        "datname", "size"
    ];
}

impl DbClient {
    pub fn lock_info(&mut self) -> Result<Vec<LockInfo>, Box<dyn Error>> {
        use diesel::sql_query;
        let results = sql_query(queries::LOCK_INFO).load::<LockInfo>(&mut self.conn)?;
        Ok(results)
    } 

    pub fn table_bloat(&mut self) -> Result<Vec<TableBloat>, Box<dyn Error>> {
        use diesel::sql_query;
        let results = sql_query(queries::TABLE_BLOAT).load::<TableBloat>(&mut self.conn)?;
        Ok(results)
    }

    pub fn active_connections(&mut self) -> Result<Vec<ActiveConnection>, Box<dyn Error>> {
        use diesel::sql_query;
        let results = sql_query(queries::ACTIVE_CONNECTIONS).load::<ActiveConnection>(&mut self.conn)?;
        Ok(results)
    }

    pub fn database_sizes(&mut self) -> Result<Vec<DatabaseSize>, Box<dyn Error>> {
        use diesel::sql_query;
        let results = sql_query(queries::DATABASE_SIZES).load::<DatabaseSize>(&mut self.conn)?;
        Ok(results)
    }
}

