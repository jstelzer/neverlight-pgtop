use crate::pgutils::DbClient;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::task;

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
        ]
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
}

impl<'a> App<'a> {
    pub fn poll_updates(&mut self) {
        use UiUpdate::*;
        while let Ok(update) = self.update_rx.try_recv() {
            match update {
                LockInfo(rows) => self.lock_info_rows = Some(rows),
                ActiveConnections(res) => match res {
                    Ok(rows) => {
                        self.active_connections_error = None;
                        self.active_connections_rows = Some(rows)
                    }
                    Err(e) => {
                        self.active_connections_error = Some(e);
                        self.active_connections_rows = None;
                    }
                },
                DatabaseSizes(rows) => self.database_sizes_rows = Some(rows),
                LongRunningTransactions(rows) => self.long_running_transactions_rows = Some(rows),
                IdleInTransaction(rows) => self.idle_in_transaction_rows = Some(rows),
                SlowQueries(rows) => self.slow_queries_rows = Some(rows),
                HighIOTables(rows) => self.high_io_tables_rows = Some(rows),
                TempFileUsage(rows) => self.temp_file_usage_rows = Some(rows),
                TableBloat(rows) => self.table_bloat_rows = Some(rows),
                AutoVacuumStats(rows) => self.auto_vacuum_stats_rows = Some(rows),
                CheckpointStats(rows) => self.checkpoint_stats_rows = Some(rows),
                IndexBloat(rows) => self.index_bloat_rows = Some(rows),
                ToastStats(rows) => self.toast_stats_rows = Some(rows),
                ConfigCheck(res) => match res {
                    Ok(rows) => {
                        self.config_check_error = None;
                        self.config_check_rows = Some(rows)
                    }
                    Err(e) => {
                        self.config_check_error = Some(e);
                        self.config_check_rows = None;
                    }
                },
            }
            // After applying one update, allow next fetch
            self.fetch_state = FetchState::Idle;
        }
    }

    pub fn maybe_start_fetch(&mut self) {
        if self.fetch_state != FetchState::Idle {
            return;
        }
        let tx = self.update_tx.clone();
        let client = self.dbclient.clone();
        let which = self.selected_query;
        self.fetch_state = FetchState::Fetching;
        task::spawn(async move {
            use crate::app::PredefinedQuery as Q;
            use UiUpdate as U;
            let send = |u: U| {
                let _ = tx.send(u);
            };
            match which {
                Q::LockInfo => match client.lock_info().await {
                    Ok(rows) => send(U::LockInfo(rows)),
                    Err(e) => {
                        eprintln!("Failed to fetch lock info: {}", e);
                    }
                },
                Q::ActiveConnections => match client.active_connections().await {
                    Ok(rows) => send(U::ActiveConnections(Ok(rows))),
                    Err(e) => send(U::ActiveConnections(Err(format!(
                        "Failed to fetch active connections: {}",
                        e
                    )))),
                },
                Q::DatabaseSizes => match client.database_sizes().await {
                    Ok(rows) => send(U::DatabaseSizes(rows)),
                    Err(e) => eprintln!("Failed to fetch database sizes: {}", e),
                },
                Q::LongRunningTransactions => match client.long_running_transactions().await {
                    Ok(rows) => send(U::LongRunningTransactions(rows)),
                    Err(e) => eprintln!("Failed to fetch long running transactions: {}", e),
                },
                Q::IdleInTransaction => match client.idle_in_transaction().await {
                    Ok(rows) => send(U::IdleInTransaction(rows)),
                    Err(e) => eprintln!("Failed to fetch idle in transaction: {}", e),
                },
                Q::SlowQueries => match client.slow_queries().await {
                    Ok(rows) => send(U::SlowQueries(rows)),
                    Err(e) => eprintln!("Failed to fetch slow queries: {}", e),
                },
                Q::HighIOTables => match client.high_io_tables().await {
                    Ok(rows) => send(U::HighIOTables(rows)),
                    Err(e) => eprintln!("Failed to fetch high IO tables: {}", e),
                },
                Q::TempFileUsage => match client.temp_file_usage().await {
                    Ok(rows) => send(U::TempFileUsage(rows)),
                    Err(e) => eprintln!("Failed to fetch temp file usage: {}", e),
                },
                Q::TableBloat => match client.table_bloat().await {
                    Ok(rows) => send(U::TableBloat(rows)),
                    Err(e) => eprintln!("Failed to fetch table bloat: {}", e),
                },
                Q::AutovacuumStats => match client.auto_vacuum_stats().await {
                    Ok(rows) => send(U::AutoVacuumStats(rows)),
                    Err(e) => eprintln!("Failed to fetch autovacuum stats: {}", e),
                },
                Q::BgWriterStats => match client.checkpoint_stats_pg17().await {
                    Ok(rows) => send(U::CheckpointStats(rows)),
                    Err(e) => eprintln!("Failed to fetch checkpoint stats: {}", e),
                },
                Q::CheckpointStats => match client.checkpoint_stats_pg17().await {
                    Ok(rows) => send(U::CheckpointStats(rows)),
                    Err(e) => eprintln!("Failed to fetch checkpoint stats: {}", e),
                },
                Q::IndexBloat => match client.index_bloat().await {
                    Ok(rows) => send(U::IndexBloat(rows)),
                    Err(e) => eprintln!("Failed to fetch index bloat: {}", e),
                },
                Q::ToastUsage => match client.toast_stats().await {
                    Ok(rows) => send(U::ToastStats(rows)),
                    Err(e) => eprintln!("Failed to fetch toast stats: {}", e),
                },
                Q::ConfigCheck => match client.config_check().await {
                    Ok(rows) => send(U::ConfigCheck(Ok(rows))),
                    Err(e) => send(U::ConfigCheck(Err(format!(
                        "Failed to fetch config check: {}",
                        e
                    )))),
                },
            }
        });
    }
}

impl<'a> App<'a> {
    #[allow(dead_code)]
    pub async fn fetch_selected(&mut self) {
        match self.selected_query {
            PredefinedQuery::LockInfo => {
                self.lock_info_rows = match self.dbclient.lock_info().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch lock info: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::ActiveConnections => match self.dbclient.active_connections().await {
                Ok(rows) => {
                    self.active_connections_error = None;
                    self.active_connections_rows = Some(rows);
                }
                Err(e) => {
                    let msg = format!("Failed to fetch active connections: {}", e);
                    eprintln!("{}", msg);
                    self.active_connections_error = Some(msg);
                    self.active_connections_rows = None;
                }
            },
            PredefinedQuery::DatabaseSizes => {
                self.database_sizes_rows = match self.dbclient.database_sizes().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch database sizes: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::LongRunningTransactions => {
                self.long_running_transactions_rows =
                    match self.dbclient.long_running_transactions().await {
                        Ok(rows) => Some(rows),
                        Err(e) => {
                            eprintln!("Failed to fetch long running transactions: {}", e);
                            None
                        }
                    };
            }
            PredefinedQuery::IdleInTransaction => {
                self.idle_in_transaction_rows = match self.dbclient.idle_in_transaction().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch idle in transaction: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::SlowQueries => {
                self.slow_queries_rows = match self.dbclient.slow_queries().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch slow queries: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::HighIOTables => {
                self.high_io_tables_rows = match self.dbclient.high_io_tables().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch high IO tables: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::TempFileUsage => {
                self.temp_file_usage_rows = match self.dbclient.temp_file_usage().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch temp file usage: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::AutovacuumStats => {
                self.auto_vacuum_stats_rows = match self.dbclient.auto_vacuum_stats().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch autovacuum stats: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::ConfigCheck => match self.dbclient.config_check().await {
                Ok(rows) => {
                    self.config_check_error = None;
                    self.config_check_rows = Some(rows);
                }
                Err(e) => {
                    let msg = format!("Failed to fetch config check: {}", e);
                    eprintln!("{}", msg);
                    self.config_check_error = Some(msg);
                    self.config_check_rows = None;
                }
            },
            PredefinedQuery::BgWriterStats => {
                // Not implemented yet
            }
            PredefinedQuery::CheckpointStats => {
                self.checkpoint_stats_rows = match self.dbclient.checkpoint_stats_pg17().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch checkpoint stats: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::IndexBloat => {
                self.index_bloat_rows = match self.dbclient.index_bloat().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch index bloat: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::ToastUsage => {
                self.toast_stats_rows = match self.dbclient.toast_stats().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch toast stats: {}", e);
                        None
                    }
                };
            }
            PredefinedQuery::TableBloat => {
                self.table_bloat_rows = match self.dbclient.table_bloat().await {
                    Ok(rows) => Some(rows),
                    Err(e) => {
                        eprintln!("Failed to fetch table bloat: {}", e);
                        None
                    }
                };
            }
        }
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
    // Non-blocking fetch state machine
    fetch_state: FetchState,
    update_tx: UnboundedSender<UiUpdate>,
    update_rx: UnboundedReceiver<UiUpdate>,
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
            fetch_state: FetchState::Idle,
            update_tx: tx,
            update_rx: rx,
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
        // Reset scroll when changing tabs
        self.table_scroll = 0;
    }

    pub fn on_left(&mut self) {
        // Remember current tab's selection
        let old_index = self.tabs.index;
        self.selected_query_per_tab[old_index] = self.selected_query;
        // Navigate
        self.tabs.previous();
        // Restore selection for new tab
        self.selected_query = self.selected_query_per_tab[self.tabs.index];
        // Reset scroll when changing tabs
        self.table_scroll = 0;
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
                }
                KeyCode::Esc => {
                    self.query_modal_open = false;
                }
                _ => {}
            }
        } else {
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
                KeyCode::Down => {
                    // Increment scroll; clamped during render
                    self.table_scroll = self.table_scroll.saturating_add(1);
                }
                KeyCode::Up => {
                    if self.table_scroll > 0 {
                        self.table_scroll -= 1;
                    }
                }
                KeyCode::PageDown => {
                    // Jump down by a larger step; clamped during render
                    self.table_scroll = self.table_scroll.saturating_add(10);
                }
                KeyCode::PageUp => {
                    self.table_scroll = self.table_scroll.saturating_sub(10);
                }
                KeyCode::Home => {
                    self.table_scroll = 0;
                }
                KeyCode::End => {
                    // Set to a large value; render clamps to max
                    self.table_scroll = usize::MAX / 2;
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
}
