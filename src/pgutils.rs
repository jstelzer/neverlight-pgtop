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
pub use clorinde::queries::stats::SchemaBySize;
pub use clorinde::queries::stats::TableBloat;
pub use clorinde::queries::stats::ToastStats;

// Macro to generate repetitive query methods
macro_rules! define_query_method {
    ($method_name:ident, $return_type:ty, $query_path:path) => {
        pub async fn $method_name(&self) -> Result<Vec<$return_type>, Box<dyn Error>> {
            let client = self.pool.get().await?;
            let rows = $query_path().bind(&client).all().await?;
            Ok(rows)
        }
    };
}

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

    // Generate all query methods using the macro
    define_query_method!(
        long_running_transactions,
        LongRunningTransactions,
        clorinde::queries::activity::long_running_transactions
    );
    define_query_method!(
        active_connections,
        ActiveConnections,
        clorinde::queries::activity::active_connections
    );
    define_query_method!(
        database_sizes,
        DatabaseSizes,
        clorinde::queries::stats::database_sizes
    );
    define_query_method!(
        high_io_tables,
        HighIoTables,
        clorinde::queries::activity::high_io_tables
    );
    define_query_method!(
        idle_in_transaction,
        IdleInTransaction,
        clorinde::queries::activity::idle_in_transaction
    );
    define_query_method!(lock_info, LockInfo, clorinde::queries::main::lock_info);
    define_query_method!(
        slow_queries,
        SlowQueries,
        clorinde::queries::activity::slow_queries
    );
    define_query_method!(
        table_bloat,
        TableBloat,
        clorinde::queries::stats::table_bloat
    );
    define_query_method!(
        temp_file_usage,
        TempFileUsage,
        clorinde::queries::activity::temp_file_usage
    );
    define_query_method!(
        auto_vacuum_stats,
        AutoVacuumStats,
        clorinde::queries::stats::auto_vacuum_stats
    );
    define_query_method!(
        checkpoint_stats_pg17,
        CheckpointStatsPg17,
        clorinde::queries::stats::checkpoint_stats_pg17
    );
    define_query_method!(
        index_bloat,
        IndexBloat,
        clorinde::queries::stats::index_bloat
    );
    define_query_method!(
        toast_stats,
        ToastStats,
        clorinde::queries::stats::toast_stats
    );
    define_query_method!(
        config_check,
        ConfigCheck,
        clorinde::queries::stats::config_check
    );
    define_query_method!(
        schema_by_size,
        SchemaBySize,
        clorinde::queries::stats::schema_by_size
    );
}
