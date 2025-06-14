use postgres::{Client, NoTls};
use std::error::Error;
pub struct PgClient {
    client: Client,
}

impl PgClient {
    pub fn new() -> Self {
        PgClient {
            client: Client::connect(
                &format!(
                    "host={} user={} password={} dbname={}",
                    std::env::var("PGHOST").unwrap(),
                    std::env::var("PGUSER").unwrap(),
                    std::env::var("PGPASSWORD").unwrap(),
                    std::env::var("PGDATABASE").unwrap()
                ),
                NoTls
            )
            .expect("Unable to connect to the database"),
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredefinedQuery {
    LockInfo,
    TableBloat,
    // Add more queries here as needed
}

impl PredefinedQuery {
    pub fn sql(&self) -> &'static str {
        match self {
            PredefinedQuery::LockInfo => {
                r#"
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
"#
            }
            PredefinedQuery::TableBloat => {
                r#"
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
    current_database(),
    schemaname,
    tablename,
    ROUND((CASE WHEN otta=0 THEN 0.0 ELSE sml.relpages::FLOAT/otta END)::NUMERIC,1)::text AS tbloat,
    (CASE WHEN relpages < otta THEN 0 ELSE bs*(sml.relpages-otta)::BIGINT END)::text AS wastedbytes,
    iname,
    ROUND((CASE WHEN iotta=0 OR ipages=0 THEN 0.0 ELSE ipages::FLOAT/iotta END)::NUMERIC,1)::text AS ibloat,
    (CASE WHEN ipages < iotta THEN 0 ELSE bs*(ipages-iotta) END) AS wastedibytes
FROM sml
ORDER BY wastedbytes DESC
"#
            }
            // Add more queries here as needed
        }
    }
}

#[derive(Debug, Clone)]
pub struct LockInfo {
    pub pid: i32,
    pub age: String,
    pub usename: String,
    pub mode: String,
    pub locktype: String,
    pub granted: bool,
}

impl PgClient {
    pub fn get_lock_info(&mut self) -> Result<Vec<LockInfo>, Box<dyn Error>> {
        let rows = self.run_predefined_query(PredefinedQuery::LockInfo)?;
        let mut locks = Vec::new();
        for row in rows {
            let lock = LockInfo {
                pid: row.get(0),
                age: row.get(1),
                usename: row.get(2),
                mode: row.get(4),
                locktype: row.get(5),
                granted: row.get(6),
            };
            locks.push(lock);
        }
        Ok(locks)
    }

    pub fn run_predefined_query(&mut self, query: PredefinedQuery) -> Result<Vec<postgres::Row>, Box<dyn Error>> {
        let rows = self.client.query(query.sql(), &[])?;
        Ok(rows)
    }
}
