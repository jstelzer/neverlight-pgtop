use clorinde::deadpool_postgres::{Config as PoolConfig, ManagerConfig, Pool, RecyclingMethod};
use std::error::Error;
use tokio_postgres::NoTls;

use crate::remote::RemoteConfig;

pub use clorinde::queries::named_queries::ActiveConnections;
pub use clorinde::queries::named_queries::AutoVacuumStats;
pub use clorinde::queries::named_queries::CheckpointStatsPg17;
pub use clorinde::queries::named_queries::DatabaseSizes;
pub use clorinde::queries::named_queries::HighIoTables;
pub use clorinde::queries::named_queries::IdleInTransaction;
pub use clorinde::queries::named_queries::IndexBloat;
pub use clorinde::queries::named_queries::LockInfo;
pub use clorinde::queries::named_queries::LongRunningTransactions;
pub use clorinde::queries::named_queries::SlowQueries;
pub use clorinde::queries::named_queries::TableBloat;
pub use clorinde::queries::named_queries::TempFileUsage;
pub use clorinde::queries::named_queries::ToastStats;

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
        let rows = clorinde::queries::named_queries::long_running_transactions()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn active_connections(&self) -> Result<Vec<ActiveConnections>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::active_connections()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn database_sizes(&self) -> Result<Vec<DatabaseSizes>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::database_sizes()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn high_io_tables(&self) -> Result<Vec<HighIoTables>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::high_io_tables()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn idle_in_transaction(&self) -> Result<Vec<IdleInTransaction>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::idle_in_transaction()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn lock_info(&self) -> Result<Vec<LockInfo>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::lock_info()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn slow_queries(&self) -> Result<Vec<SlowQueries>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::slow_queries()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn table_bloat(&self) -> Result<Vec<TableBloat>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::table_bloat()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn temp_file_usage(&self) -> Result<Vec<TempFileUsage>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::temp_file_usage()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn auto_vacuum_stats(&self) -> Result<Vec<AutoVacuumStats>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::auto_vacuum_stats()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn checkpoint_stats_pg17(&self) -> Result<Vec<CheckpointStatsPg17>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::checkpoint_stats_pg17()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn index_bloat(&self) -> Result<Vec<IndexBloat>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::index_bloat()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }

    pub async fn toast_stats(&self) -> Result<Vec<ToastStats>, Box<dyn Error>> {
        let client = self.pool.get().await?;
        let rows = clorinde::queries::named_queries::toast_stats()
            .bind(&client)
            .all()
            .await?;
        Ok(rows)
    }
}
