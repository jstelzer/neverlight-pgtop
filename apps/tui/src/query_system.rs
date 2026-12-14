pub use crate::catalog::PredefinedQuery;
use crate::catalog::RowStrings;
use pgtop_core::db::DbClient;
use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

/// A query's result as display strings: rows of cells in column order.
#[derive(Debug)]
pub struct QueryResult {
    pub rows: Vec<Vec<String>>,
    pub error: Option<String>,
    pub query_name: String,
    pub field_metadata: Vec<pgtop_queries::types::FieldMetadata>,
}

impl QueryResult {
    pub fn success(
        rows: Vec<Vec<String>>,
        query_name: String,
        field_metadata: Vec<pgtop_queries::types::FieldMetadata>,
    ) -> Self {
        Self {
            rows,
            error: None,
            query_name,
            field_metadata,
        }
    }

    pub fn error(error: String, query_name: String) -> Self {
        Self {
            rows: vec![],
            error: Some(error),
            query_name,
            field_metadata: vec![],
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }
}

// Query update messages
#[derive(Debug)]
pub enum QueryUpdate {
    Success(PredefinedQuery, QueryResult),
    Error(PredefinedQuery, String),
    ConnectionInfo(crate::app::ConnectionInfo),
}

/// The tabs, left to right. All but the last show three panes; the last
/// is the Queries tab, one query picked from the modal.
pub const TAB_TITLES: [&str; 5] = ["Main", "Activity", "Stats", "Health", "Queries"];
pub const QUERIES_TAB: usize = TAB_TITLES.len() - 1;

impl PredefinedQuery {
    /// The panes' queries (top, bottom left, bottom right) of a pane tab;
    /// None for the Queries tab.
    pub fn pane_tab_queries(tab: usize) -> Option<&'static [PredefinedQuery]> {
        match tab {
            0 => Some(Self::main_tab_queries()),
            1 => Some(Self::activity_tab_queries()),
            2 => Some(Self::stats_tab_queries()),
            3 => Some(Self::health_tab_queries()),
            _ => None,
        }
    }

    /// The outage risks, without asking.
    pub fn health_tab_queries() -> &'static [PredefinedQuery] {
        &[
            PredefinedQuery::WraparoundRisk,   // Top pane
            PredefinedQuery::ReplicationSlots, // Bottom left
            PredefinedQuery::XminHorizon,      // Bottom right
        ]
    }

    // Only queries available in the dropdown modal (Queries tab)
    pub fn modal_queries() -> &'static [PredefinedQuery] {
        &[
            PredefinedQuery::TableBloat,
            PredefinedQuery::IndexBloat,
            PredefinedQuery::ToastUsage,
            PredefinedQuery::TempFileUsage,
            PredefinedQuery::ConfigCheck,
            PredefinedQuery::SchemaBySize,
            PredefinedQuery::BlockingChains,
            PredefinedQuery::LargestTables,
            PredefinedQuery::LargestIndexes,
            PredefinedQuery::PreparedXacts,
            PredefinedQuery::WaitEvents,
            PredefinedQuery::ConnectionHeadroom,
            PredefinedQuery::TopStatements,
            PredefinedQuery::ReplicationLag,
            PredefinedQuery::WalArchiver,
            PredefinedQuery::DatabaseCounters,
            PredefinedQuery::MaintenanceProgress,
            PredefinedQuery::AutovacuumStats,
            PredefinedQuery::InvalidIndexes,
            PredefinedQuery::UnusedIndexes,
            PredefinedQuery::SequencesNearLimit,
            PredefinedQuery::VacuumOverdue,
            PredefinedQuery::SettingsNotInEffect,
        ]
    }

    // Queries for each tab (3 queries per tab for 3-pane layout)
    pub fn main_tab_queries() -> &'static [PredefinedQuery] {
        &[
            PredefinedQuery::ActiveConnections, // Top pane
            PredefinedQuery::LockInfo,          // Bottom left
            PredefinedQuery::DatabaseSizes,     // Bottom right
        ]
    }

    pub fn activity_tab_queries() -> &'static [PredefinedQuery] {
        &[
            PredefinedQuery::SlowQueries,             // Top pane
            PredefinedQuery::LongRunningTransactions, // Bottom left
            PredefinedQuery::IdleInTransaction,       // Bottom right
        ]
    }

    pub fn stats_tab_queries() -> &'static [PredefinedQuery] {
        &[
            PredefinedQuery::HighIOTables,    // Top pane
            PredefinedQuery::CheckpointStats, // Bottom left
            PredefinedQuery::IoStats,         // Bottom right
        ]
    }
}

// Simplified approach using function pointers instead of complex traits
pub type QueryExecutorFn = Arc<
    dyn Fn(DbClient) -> BoxFuture<'static, Result<QueryResult, Box<dyn Error + Send + Sync>>>
        + Send
        + Sync,
>;

use std::future::Future;
use std::pin::Pin;
type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

// Query metadata
#[derive(Debug, Clone)]
pub struct QueryInfo {
    pub name: &'static str,
    pub loading_message: &'static str,
}

// Registry to manage all available queries
pub struct QueryRegistry {
    executors: HashMap<PredefinedQuery, QueryExecutorFn>,
    info: HashMap<PredefinedQuery, QueryInfo>,
}

impl QueryRegistry {
    pub fn new() -> Self {
        Self {
            executors: HashMap::new(),
            info: HashMap::new(),
        }
    }

    pub fn register<F, Fut, T>(
        &mut self,
        query_type: PredefinedQuery,
        info: QueryInfo,
        executor_fn: F,
    ) where
        F: Fn(DbClient) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Vec<T>, Box<dyn Error + Send + Sync>>> + Send + 'static,
        T: RowStrings + Send + 'static,
    {
        let info_clone = info.clone();
        let executor: QueryExecutorFn = Arc::new(move |client| {
            let fut = executor_fn(client);
            let info = info_clone.clone();
            Box::pin(async move {
                match fut.await {
                    Ok(rows) => Ok(QueryResult::success(
                        rows.iter().map(RowStrings::to_strings).collect(),
                        info.name.to_string(),
                        T::field_metadata().to_vec(),
                    )),
                    Err(e) => Ok(QueryResult::error(e.to_string(), info.name.to_string())),
                }
            })
        });

        self.executors.insert(query_type, executor);
        self.info.insert(query_type, info);
    }

    pub fn execute_query(
        &self,
        query_type: PredefinedQuery,
        client: DbClient,
        tx: UnboundedSender<QueryUpdate>,
    ) {
        if let Some(executor) = self.executors.get(&query_type) {
            let executor = Arc::clone(executor);
            tokio::spawn(async move {
                match executor(client).await {
                    Ok(result) => {
                        let _ = tx.send(QueryUpdate::Success(query_type, result));
                    }
                    Err(e) => {
                        let _ = tx.send(QueryUpdate::Error(query_type, e.to_string()));
                    }
                }
            });
        } else {
            // Send error for unregistered queries
            let _ = tx.send(QueryUpdate::Error(
                query_type,
                "Query not implemented yet".to_string(),
            ));
        }
    }

    pub fn get_info(&self, query_type: PredefinedQuery) -> Option<&QueryInfo> {
        self.info.get(&query_type)
    }
}
