use diesel::prelude::*;
use diesel::pg::PgConnection;
use std::env;
use std::error::Error;

pub struct DbClient {
    pub conn: PgConnection,
}

impl DbClient {
    pub fn new() -> Self {
        let database_url = match env::var("DATABASE_URL") {
            Ok(url) => url,
            Err(_) => {
                let host = env::var("PGHOST").unwrap_or_else(|_| "localhost".to_string());
                let user = env::var("PGUSER").unwrap_or_else(|_| "postgres".to_string());
                let password = env::var("PGPASSWORD").unwrap_or_else(|_| "postgres".to_string());
                let db = env::var("PGDATABASE").unwrap_or_else(|_| "postgres".to_string());
                format!("postgres://{}:{}@{}:5432/{}", user, password, host, db)
            }
        };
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
        let results = sql_query(r#"
            SELECT datname, pid, usename, state, backend_xmin, xact_start
            FROM pg_stat_activity
            WHERE backend_xmin IS NOT NULL
            ORDER BY age(backend_xmin) DESC
        "#).load::<LongRunningTransaction>(&mut self.conn)?;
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
        let results = sql_query(r#"
            SELECT
                S.pid,
                age(clock_timestamp(), query_start)::text,
                usename,
                query,
                L.mode,
                L.locktype,
                L.granted
            FROM pg_stat_activity S
            INNER JOIN pg_locks L ON S.pid = L.pid
            ORDER BY L.granted, L.pid DESC
        "#).load::<LockInfo>(&mut self.conn)?;
        Ok(results)
    } 

    pub fn table_bloat(&mut self) -> Result<Vec<TableBloat>, Box<dyn Error>> {
        use diesel::sql_query;
        let results = sql_query(r#"
            WITH foo AS (
                SELECT
                    schemaname,
                    tablename,
                    hdr,
                    ma,
                    bs,
                    SUM((1-null_frac)*avg_width) AS datawidth,
                    MAX(null_frac) AS maxfracsum,
                    hdr + (
                        SELECT 1 + COUNT(*)/8
                        FROM pg_stats s2
                        WHERE null_frac <> 0
                          AND s2.schemaname = s.schemaname
                          AND s2.tablename = s.tablename
                    ) AS nullhdr
                FROM pg_stats s,
                    (
                        SELECT
                            (SELECT current_setting('block_size')::NUMERIC) AS bs,
                            CASE WHEN SUBSTRING(v,12,3) IN ('8.0','8.1','8.2') THEN 27 ELSE 23 END AS hdr,
                            CASE WHEN v ~ 'mingw32' THEN 8 ELSE 4 END AS ma
                        FROM (SELECT version() AS v) AS foo
                    ) AS constants
                GROUP BY 1,2,3,4,5
            ),
            rs AS (
                SELECT
                    ma,
                    bs,
                    schemaname,
                    tablename,
                    (datawidth + (hdr + ma - (CASE WHEN hdr%ma=0 THEN ma ELSE hdr%ma END)))::NUMERIC AS datahdr,
                    (maxfracsum * (nullhdr + ma - (CASE WHEN nullhdr%ma=0 THEN ma ELSE nullhdr%ma END))) AS nullhdr2
                FROM foo
            ),
            sml AS (
                SELECT
                    schemaname,
                    tablename,
                    cc.reltuples,
                    cc.relpages,
                    bs,
                    CEIL((cc.reltuples * ((datahdr + ma - (CASE WHEN datahdr%ma=0 THEN ma ELSE datahdr%ma END)) + nullhdr2 + 4)) / (bs-20::FLOAT)) AS otta,
                    COALESCE(c2.relname,'?') AS iname,
                    COALESCE(c2.reltuples,0) AS ituples,
                    COALESCE(c2.relpages,0) AS ipages,
                    COALESCE(CEIL((c2.reltuples * (datahdr-12)) / (bs-20::FLOAT)),0) AS iotta
                FROM rs
                JOIN pg_class cc ON cc.relname = rs.tablename
                JOIN pg_namespace nn ON cc.relnamespace = nn.oid
                    AND nn.nspname = rs.schemaname
                    AND nn.nspname <> 'information_schema'
                LEFT JOIN pg_index i ON indrelid = cc.oid
                LEFT JOIN pg_class c2 ON c2.oid = i.indexrelid
            )
            SELECT
                current_database() as current_database,
                schemaname,
                tablename,
                ROUND((CASE WHEN otta=0 THEN 0.0 ELSE sml.relpages::FLOAT/otta END)::NUMERIC,1)::text AS tbloat,
                (CASE WHEN relpages < otta THEN 0 ELSE bs*(sml.relpages-otta)::BIGINT END)::text AS wastedbytes,
                iname,
                ROUND((CASE WHEN iotta=0 OR ipages=0 THEN 0.0 ELSE ipages::FLOAT/iotta END)::NUMERIC,1)::text AS ibloat,
                (CASE WHEN ipages < iotta THEN 0 ELSE bs*(ipages-iotta) END) AS wastedibytes
            FROM sml
            ORDER BY wastedbytes DESC
        "#).load::<TableBloat>(&mut self.conn)?;
        Ok(results)
    }

    pub fn active_connections(&mut self) -> Result<Vec<ActiveConnection>, Box<dyn Error>> {
        use diesel::sql_query;
        let results = sql_query(r#"
           -- SELECT datname, usename, client_addr, application_name, state, query_start, query
           SELECT datname, usename, client_addr::text, application_name, state, query_start, query
            FROM pg_stat_activity
            ORDER BY query_start DESC
        "#).load::<ActiveConnection>(&mut self.conn)?;
        Ok(results)
    }

    pub fn database_sizes(&mut self) -> Result<Vec<DatabaseSize>, Box<dyn Error>> {
        use diesel::sql_query;
        let results = sql_query(r#"
            SELECT datname, pg_size_pretty(pg_database_size(datname)) AS size
            FROM pg_database
            ORDER BY pg_database_size(datname) DESC
        "#).load::<DatabaseSize>(&mut self.conn)?;
        Ok(results)
    }
}

