use clorinde::deadpool_postgres::{Config as PoolConfig, ManagerConfig, Pool, RecyclingMethod};
use std::error::Error;
//use clorinde::queries::long_running_transactions;
use tokio_postgres::NoTls;

use crate::remote::RemoteConfig;

pub use clorinde::queries::active_connections::ActiveConnections;
pub use clorinde::queries::database_sizes::DatabaseSizes;
pub use clorinde::queries::high_io_tables::HighIoTables;
pub use clorinde::queries::idle_in_transaction::IdleInTransaction;
pub use clorinde::queries::lock_info::LockInfo;
pub use clorinde::queries::long_running_transactions::LongRunningTransactions;
pub use clorinde::queries::slow_queries::SlowQueries;
pub use clorinde::queries::table_bloat::TableBloat;
pub use clorinde::queries::temp_file_usage::TempFileUsage;

pub struct DbClient {
    pub pool: Pool,
}

impl DbClient {
    pub fn new(remote: &RemoteConfig, password: &str) -> Result<Self, Box<dyn Error>> {
        let mut cfg = PoolConfig::new();
        cfg.user = Some(remote.user.clone());
        cfg.password = Some(password.to_owned());
        cfg.host = Some(remote.host.clone());
        cfg.port = Some(remote.port);
        cfg.dbname = Some(remote.database.clone());
        cfg.manager = Some(ManagerConfig {
            recycling_method: RecyclingMethod::Fast,
        });
        let pool = cfg.create_pool(None, NoTls)?;
        Ok(DbClient { pool })
    }
    // async query methods go here
    pub async fn long_running_transactions(
        &self,
    ) -> Result<Vec<LongRunningTransactions>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::long_running_transactions::long_running_transactions()
            .bind(&client)
            .all()
            .await
            .unwrap();
        Ok(rows)
    }

    pub async fn active_connections(&self) -> Result<Vec<ActiveConnections>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::active_connections::active_connections()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn database_sizes(&self) -> Result<Vec<DatabaseSizes>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::database_sizes::database_sizes()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn high_io_tables(&self) -> Result<Vec<HighIoTables>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::high_io_tables::high_io_tables()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn idle_in_transaction(&self) -> Result<Vec<IdleInTransaction>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::idle_in_transaction::idle_in_transaction()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn lock_info(&self) -> Result<Vec<LockInfo>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::lock_info::lock_info()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn slow_queries(&self) -> Result<Vec<SlowQueries>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::slow_queries::slow_queries()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn table_bloat(&self) -> Result<Vec<TableBloat>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::table_bloat::table_bloat()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn temp_file_usage(&self) -> Result<Vec<TempFileUsage>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::temp_file_usage::temp_file_usage()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }
}
