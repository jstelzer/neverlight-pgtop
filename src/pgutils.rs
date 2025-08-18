use pgtop_queries::deadpool_postgres::{
    Config as PoolConfig, ManagerConfig, Pool, RecyclingMethod,
};
use std::error::Error;
use tokio_postgres::NoTls;

use crate::remote::RemoteConfig;

// Re-export types from per-tab modules
pub use pgtop_queries::queries::activity::ActiveConnections;
pub use pgtop_queries::queries::activity::HighIoTables;
pub use pgtop_queries::queries::activity::IdleInTransaction;
pub use pgtop_queries::queries::activity::LongRunningTransactions;
pub use pgtop_queries::queries::activity::SlowQueries;
pub use pgtop_queries::queries::activity::TempFileUsage;
pub use pgtop_queries::queries::blockers::BlockingChains;
pub use pgtop_queries::queries::largest_things::{LargestIndexes, LargestTables};
pub use pgtop_queries::queries::main::LockInfo;
pub use pgtop_queries::queries::stats::AutoVacuumStats;
pub use pgtop_queries::queries::stats::CheckpointStatsPg17;
pub use pgtop_queries::queries::stats::ConfigCheck;
pub use pgtop_queries::queries::stats::DatabaseSizes;
pub use pgtop_queries::queries::stats::IndexBloat;
pub use pgtop_queries::queries::stats::SchemaBySize;
pub use pgtop_queries::queries::stats::TableBloat;
pub use pgtop_queries::queries::stats::ToastStats;
pub use pgtop_queries::queries::top_bar_query::TopBarInfo;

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
        pgtop_queries::queries::activity::long_running_transactions
    );
    define_query_method!(
        active_connections,
        ActiveConnections,
        pgtop_queries::queries::activity::active_connections
    );
    define_query_method!(
        database_sizes,
        DatabaseSizes,
        pgtop_queries::queries::stats::database_sizes
    );
    define_query_method!(
        high_io_tables,
        HighIoTables,
        pgtop_queries::queries::activity::high_io_tables
    );
    define_query_method!(
        idle_in_transaction,
        IdleInTransaction,
        pgtop_queries::queries::activity::idle_in_transaction
    );
    define_query_method!(lock_info, LockInfo, pgtop_queries::queries::main::lock_info);
    define_query_method!(
        slow_queries,
        SlowQueries,
        pgtop_queries::queries::activity::slow_queries
    );
    define_query_method!(
        table_bloat,
        TableBloat,
        pgtop_queries::queries::stats::table_bloat
    );
    define_query_method!(
        temp_file_usage,
        TempFileUsage,
        pgtop_queries::queries::activity::temp_file_usage
    );
    define_query_method!(
        auto_vacuum_stats,
        AutoVacuumStats,
        pgtop_queries::queries::stats::auto_vacuum_stats
    );
    define_query_method!(
        checkpoint_stats_pg17,
        CheckpointStatsPg17,
        pgtop_queries::queries::stats::checkpoint_stats_pg17
    );
    define_query_method!(
        index_bloat,
        IndexBloat,
        pgtop_queries::queries::stats::index_bloat
    );
    define_query_method!(
        toast_stats,
        ToastStats,
        pgtop_queries::queries::stats::toast_stats
    );
    define_query_method!(
        top_bar_info,
        TopBarInfo,
        pgtop_queries::queries::top_bar_query::top_bar_info
    );
    define_query_method!(
        config_check,
        ConfigCheck,
        pgtop_queries::queries::stats::config_check
    );
    define_query_method!(
        schema_by_size,
        SchemaBySize,
        pgtop_queries::queries::stats::schema_by_size
    );
    define_query_method!(
        blocking_chains,
        BlockingChains,
        pgtop_queries::queries::blockers::blocking_chains
    );
    define_query_method!(
        largest_tables,
        LargestTables,
        pgtop_queries::queries::largest_things::largest_tables
    );
    define_query_method!(
        largest_indexes,
        LargestIndexes,
        pgtop_queries::queries::largest_things::largest_indexes
    );
}
