use crate::pgutils::DbClient;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::task;

// Macro to eliminate repetitive match statements across query types
macro_rules! query_dispatch {
    // For getting formatted strings from current query data
    ($self:expr, get_strings) => {
        match $self.selected_query {
            PredefinedQuery::LockInfo => $self
                .lock_info_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::ActiveConnections => $self
                .active_connections_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::DatabaseSizes => $self
                .database_sizes_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::LongRunningTransactions => $self
                .long_running_transactions_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::IdleInTransaction => $self
                .idle_in_transaction_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::SlowQueries => $self
                .slow_queries_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::HighIOTables => $self
                .high_io_tables_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::TempFileUsage => $self
                .temp_file_usage_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::AutovacuumStats => $self
                .auto_vacuum_stats_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::ConfigCheck => $self
                .config_check_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::BgWriterStats | PredefinedQuery::CheckpointStats => $self
                .checkpoint_stats_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::IndexBloat => $self
                .index_bloat_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::ToastUsage => $self
                .toast_stats_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::TableBloat => $self
                .table_bloat_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
            PredefinedQuery::SchemaBySize => $self
                .schema_by_size_rows
                .as_ref()
                .map(|v| v.iter().map(|r| format!("{:?}", r)).collect())
                .unwrap_or_default(),
        }
    };
    // For getting row count from current query data
    ($self:expr, get_len) => {
        match $self.selected_query {
            PredefinedQuery::LockInfo => {
                $self.lock_info_rows.as_ref().map(|v| v.len()).unwrap_or(0)
            }
            PredefinedQuery::ActiveConnections => $self
                .active_connections_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::DatabaseSizes => $self
                .database_sizes_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::LongRunningTransactions => $self
                .long_running_transactions_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::IdleInTransaction => $self
                .idle_in_transaction_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::SlowQueries => $self
                .slow_queries_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::HighIOTables => $self
                .high_io_tables_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::TempFileUsage => $self
                .temp_file_usage_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::AutovacuumStats => $self
                .auto_vacuum_stats_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::ConfigCheck => $self
                .config_check_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::BgWriterStats | PredefinedQuery::CheckpointStats => $self
                .checkpoint_stats_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::TableBloat => $self
                .table_bloat_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::IndexBloat => $self
                .index_bloat_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::ToastUsage => $self
                .toast_stats_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
            PredefinedQuery::SchemaBySize => $self
                .schema_by_size_rows
                .as_ref()
                .map(|v| v.len())
                .unwrap_or(0),
        }
    };
    // For async fetch operations with background spawning
    ($self:expr, spawn_fetch, $client:expr, $tx:expr, $query:expr) => {
        match $query {
            PredefinedQuery::LockInfo => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.lock_info().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::LockInfo(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch lock info: {}", e),
                    }
                });
            }
            PredefinedQuery::ActiveConnections => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.active_connections().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::ActiveConnections(Ok(rows)));
                        }
                        Err(e) => {
                            let _ = tx.send(UiUpdate::ActiveConnections(Err(format!(
                                "Failed to fetch active connections: {}",
                                e
                            ))));
                        }
                    }
                });
            }
            PredefinedQuery::DatabaseSizes => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.database_sizes().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::DatabaseSizes(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch database sizes: {}", e),
                    }
                });
            }
            PredefinedQuery::LongRunningTransactions => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.long_running_transactions().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::LongRunningTransactions(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch long running transactions: {}", e),
                    }
                });
            }
            PredefinedQuery::IdleInTransaction => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.idle_in_transaction().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::IdleInTransaction(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch idle in transaction: {}", e),
                    }
                });
            }
            PredefinedQuery::SlowQueries => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.slow_queries().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::SlowQueries(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch slow queries: {}", e),
                    }
                });
            }
            PredefinedQuery::HighIOTables => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.high_io_tables().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::HighIOTables(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch high IO tables: {}", e),
                    }
                });
            }
            PredefinedQuery::TempFileUsage => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.temp_file_usage().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::TempFileUsage(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch temp file usage: {}", e),
                    }
                });
            }
            PredefinedQuery::TableBloat => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.table_bloat().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::TableBloat(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch table bloat: {}", e),
                    }
                });
            }
            PredefinedQuery::AutovacuumStats => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.auto_vacuum_stats().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::AutoVacuumStats(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch autovacuum stats: {}", e),
                    }
                });
            }
            PredefinedQuery::BgWriterStats | PredefinedQuery::CheckpointStats => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.checkpoint_stats_pg17().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::CheckpointStats(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch checkpoint stats: {}", e),
                    }
                });
            }
            PredefinedQuery::IndexBloat => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.index_bloat().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::IndexBloat(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch index bloat: {}", e),
                    }
                });
            }
            PredefinedQuery::ToastUsage => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.toast_stats().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::ToastStats(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch toast stats: {}", e),
                    }
                });
            }
            PredefinedQuery::ConfigCheck => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.config_check().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::ConfigCheck(Ok(rows)));
                        }
                        Err(e) => {
                            let _ = tx.send(UiUpdate::ConfigCheck(Err(format!(
                                "Failed to fetch config check: {}",
                                e
                            ))));
                        }
                    }
                });
            }
            PredefinedQuery::SchemaBySize => {
                let client = $client.clone();
                let tx = $tx.clone();
                task::spawn(async move {
                    match client.schema_by_size().await {
                        Ok(rows) => {
                            let _ = tx.send(UiUpdate::SchemaBySize(rows));
                        }
                        Err(e) => eprintln!("Failed to fetch schema by size: {}", e),
                    }
                });
            }
        }
    };
    // For direct async fetch operations (used in fetch_selected)
    ($self:expr, direct_fetch) => {
        match $self.selected_query {
            PredefinedQuery::LockInfo => {
                $self.lock_info_rows = match $self.dbclient.lock_info().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch lock info: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::ActiveConnections => match $self.dbclient.active_connections().await {
                Ok(rows) => {
                    $self.active_connections_error = None;
                    $self.active_connections_rows = Some(rows);
                }
                Err(e) => {
                    let msg = format!("Failed to fetch active connections: {}", e);
                    eprintln!("{}", msg);
                    $self.active_connections_error = Some(msg);
                    $self.active_connections_rows = None;
                }
            },
            PredefinedQuery::DatabaseSizes => {
                $self.database_sizes_rows = match $self.dbclient.database_sizes().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch database sizes: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::LongRunningTransactions => {
                $self.long_running_transactions_rows =
                    match $self.dbclient.long_running_transactions().await {
                        Ok(rows) => Some(rows),
                        Err(e) => {
                            eprintln!("Failed to fetch long running transactions: {}", e);
                            None
                        }
                    };
            }
            PredefinedQuery::IdleInTransaction => {
                $self.idle_in_transaction_rows = match $self.dbclient.idle_in_transaction().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch idle in transaction: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::SlowQueries => {
                $self.slow_queries_rows = match $self.dbclient.slow_queries().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch slow queries: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::HighIOTables => {
                $self.high_io_tables_rows = match $self.dbclient.high_io_tables().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch high IO tables: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::TempFileUsage => {
                $self.temp_file_usage_rows = match $self.dbclient.temp_file_usage().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch temp file usage: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::AutovacuumStats => {
                $self.auto_vacuum_stats_rows = match $self.dbclient.auto_vacuum_stats().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch autovacuum stats: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::ConfigCheck => match $self.dbclient.config_check().await {
                Ok(rows) => {
                    $self.config_check_error = None;
                    $self.config_check_rows = Some(rows);
                }
                Err(e) => {
                    let msg = format!("Failed to fetch config check: {}", e);
                    eprintln!("{}", msg);
                    $self.config_check_error = Some(msg);
                    $self.config_check_rows = None;
                }
            },
            PredefinedQuery::BgWriterStats => {
                // Not implemented yet
            }
            PredefinedQuery::CheckpointStats => {
                $self.checkpoint_stats_rows = match $self.dbclient.checkpoint_stats_pg17().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch checkpoint stats: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::IndexBloat => {
                $self.index_bloat_rows = match $self.dbclient.index_bloat().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch index bloat: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::ToastUsage => {
                $self.toast_stats_rows = match $self.dbclient.toast_stats().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch toast stats: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::TableBloat => {
                $self.table_bloat_rows = match $self.dbclient.table_bloat().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch table bloat: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::SchemaBySize => {
                $self.schema_by_size_rows = match $self.dbclient.schema_by_size().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch schema by size: {}", e);
                        None
                    }
                };
            }
        }
    };
    // Helper for poll_updates to assign data from UiUpdate messages
    ($self:expr, assign_update, $update:expr) => {
        use UiUpdate::*;
        match $update {
            LockInfo(rows) => $self.lock_info_rows = Some(rows),
            ActiveConnections(res) => match res {
                Ok(rows) => {
                    $self.active_connections_error = None;
                    $self.active_connections_rows = Some(rows)
                }
                Err(e) => {
                    $self.active_connections_error = Some(e);
                    $self.active_connections_rows = None;
                }
            },
            DatabaseSizes(rows) => $self.database_sizes_rows = Some(rows),
            LongRunningTransactions(rows) => $self.long_running_transactions_rows = Some(rows),
            IdleInTransaction(rows) => $self.idle_in_transaction_rows = Some(rows),
            SlowQueries(rows) => $self.slow_queries_rows = Some(rows),
            HighIOTables(rows) => $self.high_io_tables_rows = Some(rows),
            TempFileUsage(rows) => $self.temp_file_usage_rows = Some(rows),
            TableBloat(rows) => $self.table_bloat_rows = Some(rows),
            AutoVacuumStats(rows) => $self.auto_vacuum_stats_rows = Some(rows),
            CheckpointStats(rows) => $self.checkpoint_stats_rows = Some(rows),
            IndexBloat(rows) => $self.index_bloat_rows = Some(rows),
            ToastStats(rows) => $self.toast_stats_rows = Some(rows),
            ConfigCheck(res) => match res {
                Ok(rows) => {
                    $self.config_check_error = None;
                    $self.config_check_rows = Some(rows)
                }
                Err(e) => {
                    $self.config_check_error = Some(e);
                    $self.config_check_rows = None;
                }
            },
            SchemaBySize(rows) => $self.schema_by_size_rows = Some(rows),
        }
    };
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum PredefinedQuery {
    LockInfo,
    TableBloat,
    ActiveConnections,
    DatabaseSizes,
    LongRunningTransactions,
    IdleInTransaction,
    SlowQueries,
    HighIOTables,
    TempFileUsage,
    AutovacuumStats,
    ConfigCheck,
    BgWriterStats,
    CheckpointStats,
    IndexBloat,
    ToastUsage,
    SchemaBySize,
}

impl PredefinedQuery {
    pub fn all() -> &'static [PredefinedQuery] {
        &[
            PredefinedQuery::LockInfo,
            PredefinedQuery::TableBloat,
            PredefinedQuery::ActiveConnections,
            PredefinedQuery::DatabaseSizes,
            PredefinedQuery::LongRunningTransactions,
            PredefinedQuery::IdleInTransaction,
            PredefinedQuery::SlowQueries,
            PredefinedQuery::HighIOTables,
            PredefinedQuery::TempFileUsage,
            PredefinedQuery::AutovacuumStats,
            PredefinedQuery::ConfigCheck,
            PredefinedQuery::BgWriterStats,
            PredefinedQuery::CheckpointStats,
            PredefinedQuery::IndexBloat,
            PredefinedQuery::ToastUsage,
            PredefinedQuery::SchemaBySize,
        ]
    }
}

// ---- Search helpers
impl<'a> App<'a> {
    fn clear_search(&mut self) {
        self.search_mode = false;
        self.search_input.clear();
        self.search_results.clear();
        self.search_cursor = 0;
    }

    fn collect_current_rows_as_strings(&self) -> Vec<String> {
        query_dispatch!(self, get_strings)
    }

    fn recompute_search_results(&mut self) {
        let needle = self.search_input.to_lowercase();
        let rows = self.collect_current_rows_as_strings();
        self.search_results = rows
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                if s.to_lowercase().contains(&needle) {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();
        if !self.search_results.is_empty() {
            self.search_cursor = 0;
        } else {
            self.search_cursor = 0;
        }
    }

    fn jump_to_cursor(&mut self) {
        if let Some(&row) = self.search_results.get(self.search_cursor) {
            // If searching, our UI renders over the filtered index list (search_results),
            // so scroll to the position within that filtered list. Otherwise, use absolute.
            if !self.search_input.is_empty() {
                self.table_scroll = self.search_cursor;
            } else {
                // Place matched row at top of viewport; render will clamp
                self.table_scroll = row;
            }
        }
    }

    fn commit_search(&mut self) {
        self.recompute_search_results();
        self.search_mode = false;
        self.jump_to_cursor();
    }

    fn search_next(&mut self) {
        if self.search_results.is_empty() {
            if !self.search_input.is_empty() {
                self.recompute_search_results();
            } else {
                return;
            }
        }
        if !self.search_results.is_empty() {
            self.search_cursor = (self.search_cursor + 1) % self.search_results.len();
            self.jump_to_cursor();
        }
    }

    fn search_prev(&mut self) {
        if self.search_results.is_empty() {
            if !self.search_input.is_empty() {
                self.recompute_search_results();
            } else {
                return;
            }
        }
        if !self.search_results.is_empty() {
            if self.search_cursor == 0 {
                self.search_cursor = self.search_results.len() - 1;
            } else {
                self.search_cursor -= 1;
            }
            self.jump_to_cursor();
        }
    }
}

// ---- Non-blocking fetch state & updates

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum FetchState {
    Idle,
    Fetching,
}

#[derive(Debug)]
enum UiUpdate {
    LockInfo(Vec<crate::pgutils::LockInfo>),
    ActiveConnections(Result<Vec<crate::pgutils::ActiveConnections>, String>),
    DatabaseSizes(Vec<crate::pgutils::DatabaseSizes>),
    LongRunningTransactions(Vec<crate::pgutils::LongRunningTransactions>),
    IdleInTransaction(Vec<crate::pgutils::IdleInTransaction>),
    SlowQueries(Vec<crate::pgutils::SlowQueries>),
    HighIOTables(Vec<crate::pgutils::HighIoTables>),
    TempFileUsage(Vec<crate::pgutils::TempFileUsage>),
    TableBloat(Vec<crate::pgutils::TableBloat>),
    AutoVacuumStats(Vec<crate::pgutils::AutoVacuumStats>),
    CheckpointStats(Vec<crate::pgutils::CheckpointStatsPg17>),
    IndexBloat(Vec<crate::pgutils::IndexBloat>),
    ToastStats(Vec<crate::pgutils::ToastStats>),
    ConfigCheck(Result<Vec<crate::pgutils::ConfigCheck>, String>),
    SchemaBySize(Vec<crate::pgutils::SchemaBySize>),
}

impl<'a> App<'a> {
    pub fn poll_updates(&mut self) {
        while let Ok(update) = self.update_rx.try_recv() {
            query_dispatch!(self, assign_update, update);
            // After applying one update, allow next fetch
            self.fetch_state = FetchState::Idle;
            // If a search is active, recompute matches for new data
            if !self.search_input.is_empty() {
                self.recompute_search_results();
            }
        }
    }

    pub fn maybe_start_fetch(&mut self) {
        if self.fetch_state != FetchState::Idle {
            return;
        }
        self.fetch_state = FetchState::Fetching;
        query_dispatch!(
            self,
            spawn_fetch,
            self.dbclient,
            self.update_tx,
            self.selected_query
        );
    }
}

impl<'a> App<'a> {
    #[allow(dead_code)]
    pub async fn fetch_selected(&mut self) {
        query_dispatch!(self, direct_fetch);
    }
}

use rand::distr::Uniform;
use rand::{rngs::ThreadRng, Rng};
#[derive(Clone)]
#[allow(dead_code)]
pub struct RandomSignal {
    distribution: Uniform<u64>,
    rng: ThreadRng,
}

impl Iterator for RandomSignal {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        Some(self.rng.sample(self.distribution))
    }
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct SinSignal {
    x: f64,
    interval: f64,
    period: f64,
    scale: f64,
}

impl Iterator for SinSignal {
    type Item = (f64, f64);
    fn next(&mut self) -> Option<Self::Item> {
        let point = (self.x, (self.x * 1.0 / self.period).sin() * self.scale);
        self.x += self.interval;
        Some(point)
    }
}

pub struct TabsState<'a> {
    pub titles: Vec<&'a str>,
    pub index: usize,
}

impl<'a> TabsState<'a> {
    pub fn new(titles: Vec<&'a str>) -> TabsState<'a> {
        TabsState { titles, index: 0 }
    }
    pub fn next(&mut self) {
        self.index = (self.index + 1) % self.titles.len();
    }

    pub fn previous(&mut self) {
        if self.index > 0 {
            self.index -= 1;
        } else {
            self.index = self.titles.len() - 1;
        }
    }
}
use crossterm::event::KeyCode;

pub struct App<'a> {
    pub title: &'a str,
    pub should_quit: bool,
    pub tabs: TabsState<'a>,
    pub progress: f64,

    pub dbclient: DbClient,
    pub query_modal_open: bool,
    pub query_modal_index: usize,
    pub selected_query: PredefinedQuery,
    // Remember last selected query per tab index (0: Main, 1: Activity, 2: Stats, 3: Queries)
    pub selected_query_per_tab: [PredefinedQuery; 4],
    // Scroll offset for table views
    pub table_scroll: usize,
    // Selected row (absolute index within the current dataset)
    pub selected_row: usize,
    pub lock_info_rows: Option<Vec<crate::pgutils::LockInfo>>,
    pub slow_queries_rows: Option<Vec<crate::pgutils::SlowQueries>>,
    pub database_sizes_rows: Option<Vec<crate::pgutils::DatabaseSizes>>,
    pub active_connections_rows: Option<Vec<crate::pgutils::ActiveConnections>>,
    pub active_connections_error: Option<String>,
    pub high_io_tables_rows: Option<Vec<crate::pgutils::HighIoTables>>,
    pub idle_in_transaction_rows: Option<Vec<crate::pgutils::IdleInTransaction>>,
    pub long_running_transactions_rows: Option<Vec<crate::pgutils::LongRunningTransactions>>,
    pub table_bloat_rows: Option<Vec<crate::pgutils::TableBloat>>,
    pub temp_file_usage_rows: Option<Vec<crate::pgutils::TempFileUsage>>,
    pub auto_vacuum_stats_rows: Option<Vec<crate::pgutils::AutoVacuumStats>>,
    pub checkpoint_stats_rows: Option<Vec<crate::pgutils::CheckpointStatsPg17>>,
    pub index_bloat_rows: Option<Vec<crate::pgutils::IndexBloat>>,
    pub toast_stats_rows: Option<Vec<crate::pgutils::ToastStats>>,
    pub config_check_rows: Option<Vec<crate::pgutils::ConfigCheck>>,
    pub config_check_error: Option<String>,
    pub schema_by_size_rows: Option<Vec<crate::pgutils::SchemaBySize>>,
    // Non-blocking fetch state machine
    fetch_state: FetchState,
    update_tx: UnboundedSender<UiUpdate>,
    update_rx: UnboundedReceiver<UiUpdate>,
    // Search state
    pub search_mode: bool,
    pub search_input: String,
    pub search_results: Vec<usize>,
    pub search_cursor: usize,
}

impl<'a> App<'a> {
    pub fn new(title: &'a str, dbclient: DbClient) -> App<'a> {
        // Initialize per-tab defaults
        let per_tab_defaults = [
            Self::default_query_for_tab(0),
            Self::default_query_for_tab(1),
            Self::default_query_for_tab(2),
            Self::default_query_for_tab(3),
        ];
        let (tx, rx) = unbounded_channel();
        App {
            title,
            should_quit: false,
            tabs: TabsState::new(vec!["Main", "Activity", "Stats", "Queries"]),
            progress: 0.0,
            dbclient,
            query_modal_open: false,
            query_modal_index: 0,
            selected_query: per_tab_defaults[0],
            selected_query_per_tab: per_tab_defaults,
            table_scroll: 0,
            selected_row: 0,
            lock_info_rows: None,
            slow_queries_rows: None,
            database_sizes_rows: None,
            active_connections_rows: None,
            active_connections_error: None,
            high_io_tables_rows: None,
            idle_in_transaction_rows: None,
            long_running_transactions_rows: None,
            table_bloat_rows: None,
            temp_file_usage_rows: None,
            auto_vacuum_stats_rows: None,
            checkpoint_stats_rows: None,
            index_bloat_rows: None,
            toast_stats_rows: None,
            config_check_rows: None,
            config_check_error: None,
            schema_by_size_rows: None,
            fetch_state: FetchState::Idle,
            update_tx: tx,
            update_rx: rx,
            search_mode: false,
            search_input: String::new(),
            search_results: Vec::new(),
            search_cursor: 0,
        }
    }

    pub fn on_right(&mut self) {
        // Remember current tab's selection
        let old_index = self.tabs.index;
        self.selected_query_per_tab[old_index] = self.selected_query;
        // Navigate
        self.tabs.next();
        // Restore selection for new tab
        self.selected_query = self.selected_query_per_tab[self.tabs.index];
        // Reset scroll/selection when changing tabs
        self.table_scroll = 0;
        self.selected_row = 0;
        // Reset search on tab change
        self.clear_search();
    }

    pub fn on_left(&mut self) {
        // Remember current tab's selection
        let old_index = self.tabs.index;
        self.selected_query_per_tab[old_index] = self.selected_query;
        // Navigate
        self.tabs.previous();
        // Restore selection for new tab
        self.selected_query = self.selected_query_per_tab[self.tabs.index];
        // Reset scroll/selection when changing tabs
        self.table_scroll = 0;
        self.selected_row = 0;
        // Reset search on tab change
        self.clear_search();
    }

    pub fn on_key_code(&mut self, code: KeyCode) {
        let queries = PredefinedQuery::all();
        if self.query_modal_open {
            match code {
                KeyCode::Char('j') | KeyCode::Down => {
                    if self.query_modal_index + 1 < queries.len() {
                        self.query_modal_index += 1;
                    }
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    if self.query_modal_index > 0 {
                        self.query_modal_index -= 1;
                    }
                }
                KeyCode::Enter => {
                    self.selected_query = queries[self.query_modal_index];
                    self.query_modal_open = false;
                    // Jump to the Queries tab to show results of the selected query
                    self.tabs.index = 3;
                    // Remember selection for the Queries tab
                    self.selected_query_per_tab[3] = self.selected_query;
                    // Reset scroll on new selection
                    self.table_scroll = 0;
                    self.selected_row = 0;
                    // Reset search on new selection
                    self.clear_search();
                    // Trigger immediate fetch
                    self.maybe_start_fetch();
                }
                KeyCode::Esc => {
                    self.query_modal_open = false;
                }
                _ => {}
            }
        } else {
            // When in search input mode, capture text until Enter/Esc
            if self.search_mode {
                match code {
                    KeyCode::Enter => {
                        self.commit_search();
                    }
                    KeyCode::Esc => {
                        self.search_mode = false;
                        self.search_input.clear();
                    }
                    KeyCode::Backspace => {
                        self.search_input.pop();
                    }
                    KeyCode::Char(c) => {
                        self.search_input.push(c);
                    }
                    _ => {}
                }
                return;
            }
            match code {
                KeyCode::Char('q') => {
                    self.should_quit = true;
                }
                KeyCode::Char('Q') => {
                    self.query_modal_open = true;
                    self.query_modal_index = 0;
                    // Reset scroll in modal context
                    self.table_scroll = 0;
                }
                KeyCode::Char('/') => {
                    // Enter search mode
                    self.search_mode = true;
                    self.search_input.clear();
                }
                KeyCode::Char('n') => {
                    self.search_next();
                }
                KeyCode::Char('N') => {
                    self.search_prev();
                }
                KeyCode::Down => {
                    // Move selection down one row
                    let len = self.current_rows_len();
                    if self.selected_row + 1 < len {
                        self.selected_row += 1;
                    }
                    // Keep selected row at top of view for simplicity
                    self.table_scroll = self.selected_row;
                }
                KeyCode::Up => {
                    if self.selected_row > 0 {
                        self.selected_row -= 1;
                    }
                    self.table_scroll = self.selected_row;
                }
                KeyCode::PageDown => {
                    // Move selection down by a larger step
                    let len = self.current_rows_len();
                    self.selected_row =
                        (self.selected_row.saturating_add(10)).min(len.saturating_sub(1));
                    self.table_scroll = self.selected_row;
                }
                KeyCode::PageUp => {
                    self.selected_row = self.selected_row.saturating_sub(10);
                    self.table_scroll = self.selected_row;
                }
                KeyCode::Home => {
                    self.selected_row = 0;
                    self.table_scroll = 0;
                }
                KeyCode::End => {
                    let len = self.current_rows_len();
                    if len > 0 {
                        self.selected_row = len - 1;
                    }
                    self.table_scroll = self.selected_row;
                }
                _ => {}
            }
        }
    }

    pub fn on_tick(&mut self) {
        // Update progress
        self.progress += 0.001;
        if self.progress > 1.0 {
            self.progress = 0.0;
        }
        // Kick off a background fetch if idle
        self.maybe_start_fetch();
    }
}

impl<'a> App<'a> {
    fn default_query_for_tab(tab_index: usize) -> PredefinedQuery {
        match tab_index {
            // Main tab
            0 => PredefinedQuery::LockInfo,
            // Activity tab
            1 => PredefinedQuery::ActiveConnections,
            // Stats tab
            2 => PredefinedQuery::DatabaseSizes,
            // Queries tab (keep last selection; use a reasonable default)
            _ => PredefinedQuery::LockInfo,
        }
    }

    // Return number of rows for the currently selected dataset.
    fn current_rows_len(&self) -> usize {
        query_dispatch!(self, get_len)
    }
}
