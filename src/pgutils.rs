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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredefinedQuery {
    LockInfo,
    // Add more queries here as needed
}

impl PredefinedQuery {
    pub fn sql(&self) -> &'static str {
        match self {
            PredefinedQuery::LockInfo => {
                "SELECT S.pid,  age(clock_timestamp(), query_start)::text,  usename,  query,  L.mode,  L.locktype,  L.granted\n                     FROM pg_stat_activity S\n                     inner join pg_locks L on S.pid = L.pid\n                     order by L.granted, L.pid DESC"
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
    // pub query: String, // (unused)
    pub mode: String,
    pub locktype: String,
    pub granted: bool,
}

impl PgClient {
    /// Returns lock info as a vector of LockInfo structs, one per row in the query.
    pub fn get_lock_info(&mut self) -> Result<Vec<LockInfo>, Box<dyn Error>> {
        self.run_predefined_query(PredefinedQuery::LockInfo)
    }

    pub fn run_predefined_query(&mut self, query: PredefinedQuery) -> Result<Vec<LockInfo>, Box<dyn Error>> {
        match query {
            PredefinedQuery::LockInfo => {
                let mut locks = Vec::new();
                for row in self.client.query(query.sql(), &[])? {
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
            // Add more queries here as needed
        }
    }
}
