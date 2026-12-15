pub use crate::catalog::PredefinedQuery;
use crate::catalog::RowStrings;
use neverlight_pgtop_core::db::DbClient;
use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A run that didn't reach the server (#66), and why: its pane keeps the
/// rows it had.
#[derive(Debug)]
pub struct Offline(pub String);

impl std::fmt::Display for Offline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Error for Offline {}

/// A query's result as display strings: rows of cells in column order.
#[derive(Debug, Clone)]
pub struct QueryResult {
    pub rows: Vec<Vec<String>>,
    pub error: Option<String>,
    pub query_name: String,
    pub field_metadata: Vec<neverlight_pgtop_queries::types::FieldMetadata>,
    /// Shown after the name: the last run timed out, or the rows are stale,
    /// or the server couldn't be reached ("offline", with their age).
    pub note: Option<&'static str>,
    /// Set on a run that couldn't reach the server: why (#66).
    pub unreachable: Option<String>,
    /// When the rows were taken, for their age while offline.
    pub taken_at: Option<Instant>,
}

/// A duration as the top bar and pane titles show it: 42s, 3m 5s, 2h 10m.
pub fn age(d: Duration) -> String {
    let s = d.as_secs();
    match (s / 3600, (s % 3600) / 60, s % 60) {
        (0, 0, s) => format!("{s}s"),
        (0, m, s) => format!("{m}m {s}s"),
        (h, m, _) => format!("{h}h {m}m"),
    }
}

impl QueryResult {
    pub fn success(
        rows: Vec<Vec<String>>,
        query_name: String,
        field_metadata: Vec<neverlight_pgtop_queries::types::FieldMetadata>,
    ) -> Self {
        Self {
            rows,
            error: None,
            query_name,
            field_metadata,
            note: None,
            unreachable: None,
            taken_at: None,
        }
    }

    pub fn error(error: String, query_name: String) -> Self {
        Self {
            rows: vec![],
            error: Some(error),
            query_name,
            field_metadata: vec![],
            note: None,
            unreachable: None,
            taken_at: None,
        }
    }

    /// A run that couldn't reach the server: an error where there's nothing
    /// to keep, otherwise the last rows stay (`App::apply`).
    pub fn offline(why: String, query_name: String) -> Self {
        Self {
            unreachable: Some(why.clone()),
            ..Self::error(why, query_name)
        }
    }

    /// The name, with the note if there is one; offline, with the rows' age.
    pub fn title(&self) -> String {
        match (self.note, self.taken_at) {
            (Some("offline"), Some(taken_at)) => format!(
                "{} (offline, {} old)",
                self.query_name,
                age(taken_at.elapsed())
            ),
            (Some(note), _) => format!("{} ({note})", self.query_name),
            (None, _) => self.query_name.clone(),
        }
    }

    /// Note whether the rows are stale. Offline outranks stale: it says
    /// why, and how old they are.
    pub fn mark_stale(&mut self, stale: bool) {
        match (stale, self.note) {
            (_, Some("offline")) => {}
            (true, None) => self.note = Some("stale"),
            (false, Some("stale")) => self.note = None,
            _ => {}
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }
}

impl PredefinedQuery {
    // Only queries available in the dropdown modal (Queries tab)
    pub fn modal_queries() -> &'static [PredefinedQuery] {
        &[
            PredefinedQuery::TableBloat,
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
                    Err(e) => Ok(match e.downcast_ref::<Offline>() {
                        Some(offline) => {
                            QueryResult::offline(offline.0.clone(), info.name.to_string())
                        }
                        None => QueryResult::error(e.to_string(), info.name.to_string()),
                    }),
                }
            })
        });

        self.executors.insert(query_type, executor);
        self.info.insert(query_type, info);
    }

    /// Every query's executor, for the scheduler's runner.
    pub fn executors(&self) -> HashMap<PredefinedQuery, QueryExecutorFn> {
        self.executors.clone()
    }

    pub fn get_info(&self, query_type: PredefinedQuery) -> Option<&QueryInfo> {
        self.info.get(&query_type)
    }
}
