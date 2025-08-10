use clorinde::deadpool_postgres::{Config as PoolConfig, ManagerConfig, Pool, RecyclingMethod};
use std::error::Error;
use tokio_postgres::NoTls;

use crate::remote::RemoteConfig;

// Re-export types from per-tab modules
pub use clorinde::queries::activity::ActiveConnections;
pub use clorinde::queries::activity::HighIoTables;
pub use clorinde::queries::activity::IdleInTransaction;
pub use clorinde::queries::activity::LongRunningTransactions;
pub use clorinde::queries::activity::SlowQueries;
pub use clorinde::queries::activity::TempFileUsage;
pub use clorinde::queries::main::LockInfo;
pub use clorinde::queries::stats::AutoVacuumStats;
pub use clorinde::queries::stats::CheckpointStatsPg17;
pub use clorinde::queries::stats::ConfigCheck;
pub use clorinde::queries::stats::DatabaseSizes;
pub use clorinde::queries::stats::IndexBloat;
pub use clorinde::queries::stats::TableBloat;
pub use clorinde::queries::stats::ToastStats;

#[derive(Clone)]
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
        let rows = clorinde::queries::activity::long_running_transactions()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn active_connections(&self) -> Result<Vec<ActiveConnections>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::activity::active_connections()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn database_sizes(&self) -> Result<Vec<DatabaseSizes>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::stats::database_sizes()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn high_io_tables(&self) -> Result<Vec<HighIoTables>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::activity::high_io_tables()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn idle_in_transaction(&self) -> Result<Vec<IdleInTransaction>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::activity::idle_in_transaction()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn lock_info(&self) -> Result<Vec<LockInfo>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::main::lock_info()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn slow_queries(&self) -> Result<Vec<SlowQueries>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::activity::slow_queries()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn table_bloat(&self) -> Result<Vec<TableBloat>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::stats::table_bloat()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn temp_file_usage(&self) -> Result<Vec<TempFileUsage>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::activity::temp_file_usage()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn auto_vacuum_stats(&self) -> Result<Vec<AutoVacuumStats>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::stats::auto_vacuum_stats()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn checkpoint_stats_pg17(&self) -> Result<Vec<CheckpointStatsPg17>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::stats::checkpoint_stats_pg17()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn index_bloat(&self) -> Result<Vec<IndexBloat>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::stats::index_bloat()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn toast_stats(&self) -> Result<Vec<ToastStats>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::stats::toast_stats()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn config_check(&self) -> Result<Vec<ConfigCheck>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::stats::config_check()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }
}
