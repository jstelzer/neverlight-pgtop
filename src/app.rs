use crate::pgutils::DbClient;
use crate::query_system::{PredefinedQuery, QueryInfo, QueryRegistry, QueryResult, QueryUpdate};
use crossterm::event::KeyCode;
use rust_decimal::prelude::*;
use std::collections::HashMap;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

// Connection info for the top bar
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub version: Option<String>,
    pub tps: Option<f64>,             // Transactions per second
    pub qps: Option<f64>,             // Queries per second
    pub cache_hit_ratio: Option<f64>, // Cache hit percentage
    pub wal_mb_per_sec: Option<f64>,  // WAL MB/s
}

impl Default for ConnectionInfo {
    fn default() -> Self {
        Self {
            host: "unknown".to_string(),
            port: 5432,
            database: "unknown".to_string(),
            user: "unknown".to_string(),
            version: None,
            tps: None,
            qps: None,
            cache_hit_ratio: None,
            wal_mb_per_sec: None,
        }
    }
}

#[derive(Clone)]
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

// Simplified search state
#[derive(Debug, Default)]
pub struct SearchState {
    pub mode: bool,
    pub input: String,
    pub results: Vec<usize>,
    pub cursor: usize,
}

impl SearchState {
    pub fn clear(&mut self) {
        self.mode = false;
        self.input.clear();
        self.results.clear();
        self.cursor = 0;
    }

    pub fn is_active(&self) -> bool {
        !self.input.is_empty()
    }
}

// Much simpler App struct
pub struct App<'a> {
    pub title: &'a str,
    pub should_quit: bool,
    pub tabs: TabsState<'a>,

    // Single data store instead of 15+ individual fields
    pub query_results: HashMap<PredefinedQuery, QueryResult>,
    pub selected_query: PredefinedQuery,
    pub selected_query_per_tab: [PredefinedQuery; 4],

    // UI state
    pub table_scroll: usize,
    pub selected_row: usize,
    pub search_state: SearchState,

    // New UI features from TODO.md
    pub show_details: bool,    // Detail pane toggle
    pub sort_col: usize,       // Current sort column
    pub sort_desc: bool,       // Sort direction
    pub help_modal_open: bool, // Help modal state

    // Connection info for top bar
    pub connection_info: ConnectionInfo,

    // Query modal
    pub query_modal_open: bool,
    pub query_modal_index: usize,

    // Infrastructure
    dbclient: DbClient,
    pub query_registry: QueryRegistry,
    update_tx: UnboundedSender<QueryUpdate>,
    update_rx: UnboundedReceiver<QueryUpdate>,

    // Track current running query to avoid duplicates
    current_query_task: Option<PredefinedQuery>,

    // Track ticks for periodic stats refresh
    tick_counter: u32,
    // Track ticks for periodic query refresh
    query_refresh_counter: u32,
    // Configurable timing settings
    pub timing_config: crate::remote::TimingConfig,
}

impl<'a> App<'a> {
    pub fn new(
        title: &'a str,
        dbclient: DbClient,
        remote_config: &crate::remote::RemoteConfig,
    ) -> App<'a> {
        let connection_info = ConnectionInfo {
            host: remote_config.host.clone(),
            port: remote_config.port,
            database: remote_config.database.clone(),
            user: remote_config.user.clone(),
            version: None, // Will be populated later via query
            tps: None,
            qps: None,
            cache_hit_ratio: None,
            wal_mb_per_sec: None,
        };
        let per_tab_defaults = [
            Self::default_query_for_tab(0),
            Self::default_query_for_tab(1),
            Self::default_query_for_tab(2),
            Self::default_query_for_tab(3),
        ];

        let (tx, rx) = unbounded_channel();
        let mut registry = QueryRegistry::new();

        // Register the LockInfo query as proof-of-concept
        Self::register_queries(&mut registry);

        App {
            title,
            should_quit: false,
            tabs: TabsState::new(vec!["Main", "Activity", "Stats", "Queries"]),
            query_results: HashMap::new(),
            selected_query: per_tab_defaults[0],
            selected_query_per_tab: per_tab_defaults,
            table_scroll: 0,
            selected_row: 0,
            search_state: SearchState::default(),
            show_details: false,
            sort_col: 0,
            sort_desc: false,
            help_modal_open: false,
            connection_info,
            query_modal_open: false,
            query_modal_index: 0,
            dbclient,
            query_registry: registry,
            update_tx: tx,
            update_rx: rx,
            current_query_task: None,
            tick_counter: 0,
            query_refresh_counter: 0,
            timing_config: remote_config.timing.clone(),
        }
    }

    fn register_queries(registry: &mut QueryRegistry) {
        // Register LockInfo query
        registry.register(
            PredefinedQuery::LockInfo,
            QueryInfo {
                name: "Lock Info",
                loading_message: "Loading lock info...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![16; 7],
            },
            |client| async move {
                client
                    .lock_info()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        // Register Schema By Size query
        registry.register(
            PredefinedQuery::SchemaBySize,
            QueryInfo {
                name: "Schema Sizes",
                loading_message: "Loading schema sizes...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![20, 15, 20],
            },
            |client| async move {
                client
                    .schema_by_size()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        // Register ActiveConnections query
        registry.register(
            PredefinedQuery::ActiveConnections,
            QueryInfo {
                name: "Active Connections",
                loading_message: "Loading active connections...",
                supports_search: true,
                supports_selection: true,
                column_widths: vec![16; 7],
            },
            |client| async move {
                client
                    .active_connections()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        // Register DatabaseSizes query
        registry.register(
            PredefinedQuery::DatabaseSizes,
            QueryInfo {
                name: "Database Sizes",
                loading_message: "Loading database sizes...",
                supports_search: false,
                supports_selection: false,
                column_widths: vec![20, 15],
            },
            |client| async move {
                client
                    .database_sizes()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        // Register all other queries - placeholders for now
        registry.register(
            PredefinedQuery::TableBloat,
            QueryInfo {
                name: "Table Bloat",
                loading_message: "Loading table bloat...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![15, 20, 15, 15, 12],
            },
            |client| async move {
                client
                    .table_bloat()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::LongRunningTransactions,
            QueryInfo {
                name: "Long Running Transactions",
                loading_message: "Loading long running transactions...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![12, 8, 12, 10, 12, 20],
            },
            |client| async move {
                client
                    .long_running_transactions()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::IdleInTransaction,
            QueryInfo {
                name: "Idle in Transaction",
                loading_message: "Loading idle in transaction...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![12, 8, 12, 15, 15, 10, 20, 30],
            },
            |client| async move {
                client
                    .idle_in_transaction()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::SlowQueries,
            QueryInfo {
                name: "Slow Queries",
                loading_message: "Loading slow queries...",
                supports_search: true,
                supports_selection: true,
                column_widths: vec![8, 12, 12, 10, 20, 15, 30],
            },
            |client| async move {
                client
                    .slow_queries()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        // Register remaining 8 queries
        registry.register(
            PredefinedQuery::HighIOTables,
            QueryInfo {
                name: "High IO Tables",
                loading_message: "Loading high IO tables...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![15, 20, 12, 12, 12, 12],
            },
            |client| async move {
                client
                    .high_io_tables()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::TempFileUsage,
            QueryInfo {
                name: "Temp File Usage",
                loading_message: "Loading temp file usage...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![15, 20, 12, 12, 12],
            },
            |client| async move {
                client
                    .temp_file_usage()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::AutovacuumStats,
            QueryInfo {
                name: "Autovacuum Stats",
                loading_message: "Loading autovacuum stats...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![15, 20, 12, 15, 15, 15],
            },
            |client| async move {
                client
                    .auto_vacuum_stats()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::ConfigCheck,
            QueryInfo {
                name: "Config Check",
                loading_message: "Loading config check...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![25, 15, 30],
            },
            |client| async move {
                client
                    .config_check()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::BgWriterStats,
            QueryInfo {
                name: "BG Writer Stats",
                loading_message: "Loading background writer stats...",
                supports_search: false,
                supports_selection: false,
                column_widths: vec![15, 15, 15, 15, 15, 15],
            },
            |client| async move {
                // Note: using checkpoint_stats_pg17 as BG writer equivalent
                client
                    .checkpoint_stats_pg17()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::CheckpointStats,
            QueryInfo {
                name: "Checkpoint Stats",
                loading_message: "Loading checkpoint stats...",
                supports_search: false,
                supports_selection: false,
                column_widths: vec![15, 15, 15, 15, 15, 15],
            },
            |client| async move {
                client
                    .checkpoint_stats_pg17()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::IndexBloat,
            QueryInfo {
                name: "Index Bloat",
                loading_message: "Loading index bloat...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![15, 20, 20, 12, 12, 12],
            },
            |client| async move {
                client
                    .index_bloat()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );

        registry.register(
            PredefinedQuery::ToastUsage,
            QueryInfo {
                name: "Toast Usage",
                loading_message: "Loading toast usage...",
                supports_search: false,
                supports_selection: true,
                column_widths: vec![15, 20, 12, 12, 12, 15],
            },
            |client| async move {
                client
                    .toast_stats()
                    .await
                    .map_err(|e| format!("Query error: {}", e).into())
            },
        );
    }

    fn default_query_for_tab(tab_index: usize) -> PredefinedQuery {
        match tab_index {
            0 => PredefinedQuery::LockInfo,
            1 => PredefinedQuery::ActiveConnections,
            2 => PredefinedQuery::DatabaseSizes,
            _ => PredefinedQuery::LockInfo,
        }
    }

    // Much simpler query fetching - no massive macros!
    pub fn fetch_query(&mut self, query_type: PredefinedQuery) {
        // Only start a new query if we're not already running this one
        if self.current_query_task != Some(query_type) {
            self.current_query_task = Some(query_type);
            self.query_registry.execute_query(
                query_type,
                self.dbclient.clone(),
                self.update_tx.clone(),
            );
        }
    }

    // Simple polling for updates
    pub fn poll_updates(&mut self) {
        while let Ok(update) = self.update_rx.try_recv() {
            match update {
                QueryUpdate::Success(query_type, result) => {
                    self.query_results.insert(query_type, result);
                    // Clear the running task if it matches
                    if self.current_query_task == Some(query_type) {
                        self.current_query_task = None;
                    }
                    // If search is active, recompute for new data
                    if self.search_state.is_active() {
                        self.recompute_search_results();
                    }
                }
                QueryUpdate::Error(query_type, error) => {
                    let result = QueryResult::error(error, query_type.name().to_string());
                    self.query_results.insert(query_type, result);
                    // Clear the running task if it matches
                    if self.current_query_task == Some(query_type) {
                        self.current_query_task = None;
                    }
                }
                QueryUpdate::ConnectionInfo(connection_info) => {
                    self.connection_info = connection_info;
                }
            }
        }
    }

    // Simplified data access
    pub fn get_current_result(&self) -> Option<&QueryResult> {
        self.query_results.get(&self.selected_query)
    }

    pub fn current_rows_len(&self) -> usize {
        self.get_current_result().map(|r| r.len()).unwrap_or(0)
    }

    // Search functionality (much cleaner)
    pub fn recompute_search_results(&mut self) {
        // For now, just clear - would implement proper search logic here
        self.search_state.results.clear();
        self.search_state.cursor = 0;
    }

    // Navigation
    pub fn on_right(&mut self) {
        let old_index = self.tabs.index;
        self.selected_query_per_tab[old_index] = self.selected_query;
        self.tabs.next();
        self.selected_query = self.selected_query_per_tab[self.tabs.index];
        self.table_scroll = 0;
        self.selected_row = 0;
        self.search_state.clear();
        // Reset query refresh counter when switching tabs
        self.query_refresh_counter = 0;
    }

    pub fn on_left(&mut self) {
        let old_index = self.tabs.index;
        self.selected_query_per_tab[old_index] = self.selected_query;
        self.tabs.previous();
        self.selected_query = self.selected_query_per_tab[self.tabs.index];
        self.table_scroll = 0;
        self.selected_row = 0;
        self.search_state.clear();
        // Reset query refresh counter when switching tabs
        self.query_refresh_counter = 0;
    }

    // Simplified key handling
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
                    self.tabs.index = 3;
                    self.selected_query_per_tab[3] = self.selected_query;
                    self.table_scroll = 0;
                    self.selected_row = 0;
                    self.search_state.clear();
                    // Clear any existing results to show loading state
                    self.query_results.remove(&self.selected_query);
                    self.current_query_task = None;
                    // Reset query refresh counter when manually selecting a query
                    self.query_refresh_counter = 0;
                    self.fetch_query(self.selected_query);
                }
                KeyCode::Esc => {
                    self.query_modal_open = false;
                }
                _ => {}
            }
            return;
        }

        if self.search_state.mode {
            match code {
                KeyCode::Enter => {
                    self.search_state.mode = false;
                    // Implement search commit logic
                }
                KeyCode::Esc => {
                    self.search_state.clear();
                }
                KeyCode::Backspace => {
                    self.search_state.input.pop();
                }
                KeyCode::Char(c) => {
                    self.search_state.input.push(c);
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
                self.table_scroll = 0;
            }
            KeyCode::Char('/') => {
                self.search_state.mode = true;
                self.search_state.input.clear();
            }
            KeyCode::Down => {
                let len = self.current_rows_len();
                if self.selected_row + 1 < len {
                    self.selected_row += 1;
                }
                self.table_scroll = self.selected_row;
            }
            KeyCode::Up => {
                if self.selected_row > 0 {
                    self.selected_row -= 1;
                }
                self.table_scroll = self.selected_row;
            }
            KeyCode::PageDown => {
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
            // New key bindings from TODO.md
            KeyCode::Enter => {
                // Toggle detail pane
                self.show_details = !self.show_details;
            }
            KeyCode::Char('s') => {
                // Next sort column
                if let Some(result) = self.get_current_result() {
                    let max_cols = result.field_metadata.len();
                    if max_cols > 0 {
                        self.sort_col = (self.sort_col + 1) % max_cols;
                    }
                }
            }
            KeyCode::Char('S') => {
                // Toggle sort direction
                self.sort_desc = !self.sort_desc;
            }
            KeyCode::Char('?') => {
                // Toggle help modal
                self.help_modal_open = !self.help_modal_open;
            }
            KeyCode::Esc => {
                // Close any open modals
                self.help_modal_open = false;
                self.show_details = false;
            }
            // Timing adjustment hotkeys
            KeyCode::Char('+') => {
                // Increase query refresh interval
                self.increase_query_refresh_interval();
            }
            KeyCode::Char('-') => {
                // Decrease query refresh interval
                self.decrease_query_refresh_interval();
            }
            KeyCode::Char('=') => {
                // Increase stats refresh interval
                self.increase_stats_refresh_interval();
            }
            KeyCode::Char('_') => {
                // Decrease stats refresh interval
                self.decrease_stats_refresh_interval();
            }
            _ => {}
        }
    }

    pub fn on_tick(&mut self) {
        // Auto-fetch current query if we don't have data
        if !self.query_results.contains_key(&self.selected_query) {
            self.fetch_query(self.selected_query);
        }

        // Increment tick counters
        self.tick_counter += 1;
        self.query_refresh_counter += 1;

        // Refresh current query based on configured interval
        if self.query_refresh_counter >= self.timing_config.query_refresh_seconds {
            self.query_refresh_counter = 0;
            // Refresh the currently selected query
            self.fetch_query(self.selected_query);
        }

        // Refresh live stats based on configured interval
        if self.tick_counter >= self.timing_config.stats_refresh_seconds {
            self.tick_counter = 0;
            self.schedule_stats_refresh();
        }
    }

    // Save timing settings to config when app quits
    pub fn save_timing_settings(&self, remote_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut config = crate::remote::load_config()?;
        
        // Find and update the remote with the current timing settings
        if let Some(remote) = config.remotes.iter_mut().find(|r| r.name == remote_name) {
            remote.timing = self.timing_config.clone();
            crate::remote::save_config(&config)?;
        }
        
        Ok(())
    }

    // Methods to adjust timing settings
    pub fn increase_query_refresh_interval(&mut self) {
        self.timing_config.query_refresh_seconds = (self.timing_config.query_refresh_seconds + 1).min(60);
        // Reset counter to apply new timing immediately
        self.query_refresh_counter = 0;
    }
    
    pub fn decrease_query_refresh_interval(&mut self) {
        self.timing_config.query_refresh_seconds = (self.timing_config.query_refresh_seconds.saturating_sub(1)).max(1);
        // Reset counter to apply new timing immediately
        self.query_refresh_counter = 0;
    }
    
    pub fn increase_stats_refresh_interval(&mut self) {
        self.timing_config.stats_refresh_seconds = (self.timing_config.stats_refresh_seconds + 1).min(120);
        // Reset counter to apply new timing immediately
        self.tick_counter = 0;
    }
    
    pub fn decrease_stats_refresh_interval(&mut self) {
        self.timing_config.stats_refresh_seconds = (self.timing_config.stats_refresh_seconds.saturating_sub(1)).max(1);
        // Reset counter to apply new timing immediately
        self.tick_counter = 0;
    }

    // Schedule background stats refresh
    fn schedule_stats_refresh(&self) {
        let dbclient = self.dbclient.clone();
        let tx = self.update_tx.clone();
        let mut connection_info = self.connection_info.clone();

        tokio::spawn(async move {
            // Fetch updated stats from database
            match dbclient.top_bar_info().await {
                Ok(rows) => {
                    if let Some(stats) = rows.first() {
                        // Update PostgreSQL version (extract just version number)
                        if let Some(version_part) = stats.pg_version.split_whitespace().nth(1) {
                            connection_info.version = Some(version_part.to_string());
                        }

                        // Update cache hit ratio (convert Decimal to f64)
                        connection_info.cache_hit_ratio = stats.cache_hit_ratio.to_f64();

                        // Calculate TPS (Transactions Per Second)
                        if let (Some(current_epoch), Some(stats_reset_epoch)) = (
                            stats.current_epoch.to_f64(),
                            stats.stats_reset_epoch.to_f64(),
                        ) {
                            let uptime = current_epoch - stats_reset_epoch;
                            // If stats_reset is 0 (never reset), use a more reasonable time window
                            let effective_uptime = if stats_reset_epoch == 0.0 {
                                // Use last 24 hours for more meaningful rates when stats are never reset
                                86400.0
                            } else {
                                uptime
                            };

                            if effective_uptime > 0.0 {
                                let tps = stats.total_transactions as f64 / effective_uptime;
                                let qps = stats.total_tuples_returned as f64 / effective_uptime;

                                connection_info.tps = Some(tps);
                                connection_info.qps = Some(qps);
                            }
                        }

                        // Calculate WAL rate (MB/s) if available
                        if let (Some(current_epoch), Some(wal_reset_epoch), Some(wal_bytes)) = (
                            stats.current_epoch.to_f64(),
                            stats.wal_stats_reset_epoch.to_f64(),
                            stats.wal_bytes.to_f64(),
                        ) {
                            let wal_uptime = current_epoch - wal_reset_epoch;
                            if wal_uptime > 0.0 && wal_bytes > 0.0 {
                                let wal_mb = wal_bytes / (1024.0 * 1024.0);
                                let wal_rate = wal_mb / wal_uptime;
                                connection_info.wal_mb_per_sec = Some(wal_rate);
                            }
                        }

                        // Send updated connection info back to the main thread
                        let _ = tx.send(QueryUpdate::ConnectionInfo(connection_info));
                    }
                }
                Err(_e) => {
                    // Silently handle database errors during background refresh
                }
            }
        });
    }

    // Compatibility methods for crossterm integration
    pub fn maybe_start_fetch(&mut self) {
        self.fetch_query(self.selected_query);
    }

    // Method to fetch and update connection info (PostgreSQL version, etc.)
    pub async fn update_connection_info(&mut self) {
        // Try to get PostgreSQL version
        if let Ok(client) = self.dbclient.pool.get().await {
            if let Ok(rows) = client.query("SELECT version()", &[]).await {
                if let Some(row) = rows.first() {
                    if let Ok(version_str) = row.try_get::<_, String>(0) {
                        // Extract just the version number (e.g., "PostgreSQL 15.4" -> "15.4")
                        if let Some(version_part) = version_str.split_whitespace().nth(1) {
                            self.connection_info.version = Some(version_part.to_string());
                        }
                    }
                }
            }
        }

        // Get live statistics for the top bar
        self.update_live_stats().await;
    }

    // Method to update live statistics for the top bar using clorinde-generated query
    pub async fn update_live_stats(&mut self) {
        // Use the new top_bar_info query via DbClient
        match self.dbclient.top_bar_info().await {
            Ok(rows) => {
                if let Some(stats) = rows.first() {
                    // Update PostgreSQL version (extract just version number)
                    if let Some(version_part) = stats.pg_version.split_whitespace().nth(1) {
                        self.connection_info.version = Some(version_part.to_string());
                    }

                    // Update cache hit ratio (convert Decimal to f64)
                    self.connection_info.cache_hit_ratio = stats.cache_hit_ratio.to_f64();

                    // Calculate TPS (Transactions Per Second)
                    if let (Some(current_epoch), Some(stats_reset_epoch)) = (
                        stats.current_epoch.to_f64(),
                        stats.stats_reset_epoch.to_f64(),
                    ) {
                        let uptime = current_epoch - stats_reset_epoch;
                        // If stats_reset is 0 (never reset), use a more reasonable time window
                        let effective_uptime = if stats_reset_epoch == 0.0 {
                            // Use last 24 hours for more meaningful rates when stats are never reset
                            86400.0
                        } else {
                            uptime
                        };

                        if effective_uptime > 0.0 {
                            let tps = stats.total_transactions as f64 / effective_uptime;
                            let qps = stats.total_tuples_returned as f64 / effective_uptime;

                            self.connection_info.tps = Some(tps);
                            self.connection_info.qps = Some(qps);
                        }
                    }

                    // Calculate WAL rate (MB/s) if available
                    if let (Some(current_epoch), Some(wal_reset_epoch), Some(wal_bytes)) = (
                        stats.current_epoch.to_f64(),
                        stats.wal_stats_reset_epoch.to_f64(),
                        stats.wal_bytes.to_f64(),
                    ) {
                        let wal_uptime = current_epoch - wal_reset_epoch;
                        if wal_uptime > 0.0 && wal_bytes > 0.0 {
                            let wal_mb = wal_bytes / (1024.0 * 1024.0);
                            let wal_rate = wal_mb / wal_uptime;
                            self.connection_info.wal_mb_per_sec = Some(wal_rate);
                        }
                    }
                }
            }
            Err(_e) => {
                // Silently handle database errors to avoid cluttering output
            }
        }
    }
}

// Extension trait to add name method to PredefinedQuery
trait PredefinedQueryExt {
    fn name(&self) -> &'static str;
}

impl PredefinedQueryExt for PredefinedQuery {
    fn name(&self) -> &'static str {
        match self {
            PredefinedQuery::LockInfo => "Lock Info",
            PredefinedQuery::TableBloat => "Table Bloat",
            PredefinedQuery::ActiveConnections => "Active Connections",
            PredefinedQuery::DatabaseSizes => "Database Sizes",
            PredefinedQuery::LongRunningTransactions => "Long Running Transactions",
            PredefinedQuery::IdleInTransaction => "Idle in Transaction",
            PredefinedQuery::SlowQueries => "Slow Queries",
            PredefinedQuery::HighIOTables => "High IO Tables",
            PredefinedQuery::TempFileUsage => "Temp File Usage",
            PredefinedQuery::AutovacuumStats => "Autovacuum Stats",
            PredefinedQuery::ConfigCheck => "Config Check",
            PredefinedQuery::BgWriterStats => "BG Writer Stats",
            PredefinedQuery::CheckpointStats => "Checkpoint Stats",
            PredefinedQuery::IndexBloat => "Index Bloat",
            PredefinedQuery::ToastUsage => "Toast Usage",
            PredefinedQuery::SchemaBySize => "Schema By Size",
        }
    }
}
