use postgres::{Client, NoTls};
use std::error::Error;
//use postgres::types::Type;
pub struct PgClient {
    client: Client,
}

impl PgClient {
    pub fn new() -> Self {
        //TODO: parameterize this
        PgClient{
            client : Client::connect("host=localhost user=mental dbname=postgres", NoTls).expect("Unable to connect to the database")
        }
    }
}

impl PgClient {
    pub fn get_lock_info(&mut self) -> Result<Vec<String>, Box<dyn Error>> {
        let query = "SELECT S.pid,  age(clock_timestamp(), query_start)::text,  usename,  query,  L.mode,  L.locktype,  L.granted
                     FROM pg_stat_activity S
                     inner join pg_locks L on S.pid = L.pid
                     order by L.granted, L.pid DESC".to_owned();
        let mut text = Vec::new();
        text.push("pid | username | age | mode | locktype | granted".to_owned());
        for row in  self.client.query(&query, &[]).expect("Unable to execute query") {
            let username :String = row.get("usename");
            let pid :i32  = row.get("pid");
            let pid_str :String = pid.to_string();
            let age :String = row.get("age");
            let mode :String = row.get("mode");
            let locktype :String = row.get("locktype");
            let granted :bool = row.get("granted");
            text.push(format!("{} | {} | {} | {} | {} | {}", pid_str, username, age, mode, locktype, granted));
        }
        Ok(text)
    }
}
