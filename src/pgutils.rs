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

const LOCK_INFO_QUERY: &str = "SELECT S.pid,  age(clock_timestamp(), query_start)::text,  usename,  query,  L.mode,  L.locktype,  L.granted
                     FROM pg_stat_activity S
                     inner join pg_locks L on S.pid = L.pid
                     order by L.granted, L.pid DESC";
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
        let mut locks = Vec::new();
        for row in self.client.query(LOCK_INFO_QUERY, &[])? {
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

}
