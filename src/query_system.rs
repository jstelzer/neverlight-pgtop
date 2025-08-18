use crate::pgutils::DbClient;
use crate::ui::TableRenderable;
use std::any::Any;
use std::collections::HashMap;
use std::error::Error;
use std::fmt::Debug;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

// Simplified query result storage using Any for type erasure
#[derive(Debug)]
pub struct QueryResult {
    pub rows: Vec<Box<dyn Any + Send + Sync>>,
    pub error: Option<String>,
    pub query_name: String,
    #[allow(dead_code)]
    pub supports_search: bool,
    #[allow(dead_code)]
    pub supports_selection: bool,
    #[allow(dead_code)]
    pub column_widths: Vec<u16>,
    pub field_metadata: Vec<pgtop_queries::types::FieldMetadata>,
}

impl QueryResult {
    pub fn success<T: 'static + Send + Sync>(
        rows: Vec<T>,
        query_name: String,
        supports_search: bool,
        supports_selection: bool,
        column_widths: Vec<u16>,
        field_metadata: Vec<pgtop_queries::types::FieldMetadata>,
    ) -> Self {
        Self {
            rows: rows
                .into_iter()
                .map(|r| Box::new(r) as Box<dyn Any + Send + Sync>)
                .collect(),
            error: None,
            query_name,
            supports_search,
            supports_selection,
            column_widths,
            field_metadata,
        }
    }

    pub fn error(error: String, query_name: String) -> Self {
        Self {
            rows: vec![],
            error: Some(error),
            query_name,
            supports_search: false,
            supports_selection: false,
            column_widths: vec![],
            field_metadata: vec![],
        }
    }

    pub fn get_rows<T: 'static + Clone>(&self) -> Option<Vec<&T>> {
        self.rows
            .iter()
            .map(|r| r.downcast_ref::<T>())
            .collect::<Option<Vec<_>>>()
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

// Reorganized queries by tab layout
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum PredefinedQuery {
    // Main Tab queries (3-pane: ActiveConnections top, LockInfo/DatabaseSizes bottom)
    ActiveConnections,
    LockInfo,
    DatabaseSizes,

    // Activity Tab queries (3-pane: SlowQueries top, LongRunningTransactions/IdleInTransaction bottom)
    SlowQueries,
    LongRunningTransactions,
    IdleInTransaction,

    // Stats Tab queries (3-pane: HighIOTables top, CheckpointStats/AutovacuumStats bottom)
    HighIOTables,
    CheckpointStats,
    AutovacuumStats,

    // Queries Tab - specialized analysis (dropdown modal)
    TableBloat,
    IndexBloat,
    ToastUsage,
    TempFileUsage,
    ConfigCheck,
    SchemaBySize,
    BlockingChains,
    LargestTables,
    LargestIndexes,
}

impl PredefinedQuery {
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
            PredefinedQuery::AutovacuumStats, // Bottom right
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
    pub supports_search: bool,
    pub supports_selection: bool,
    pub column_widths: Vec<u16>,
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
        T: TableRenderable + Clone + Debug + Send + Sync + 'static,
    {
        let info_clone = info.clone();
        let executor: QueryExecutorFn = Arc::new(move |client| {
            let fut = executor_fn(client);
            let info = info_clone.clone();
            Box::pin(async move {
                match fut.await {
                    Ok(rows) => {
                        let field_metadata = if !rows.is_empty() {
                            T::field_metadata().to_vec()
                        } else {
                            vec![]
                        };
                        Ok(QueryResult::success(
                            rows,
                            info.name.to_string(),
                            info.supports_search,
                            info.supports_selection,
                            info.column_widths.clone(),
                            field_metadata,
                        ))
                    }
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
