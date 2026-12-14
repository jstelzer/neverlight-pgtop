use crate::jobs::{Consumer, Job, JobResult};
use crate::query_system::{PredefinedQuery, QUERIES_TAB, QueryRegistry, QueryResult, TAB_TITLES};
use crossterm::event::KeyCode;
use pgtop_core::config::SessionLimits;
use pgtop_core::db::DbClient;
use pgtop_core::runner::{Runner, Update, pacing};
use pgtop_core::scheduler::Freshness;
use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

// Macro for updating pane state
macro_rules! update_pane_state {
    ($self:expr, $pane:expr, $row:expr) => {
        $self.selected_row.insert($pane, $row);
        $self.table_scroll.insert($pane, $row);
    };
}

// Macro for navigation logic
macro_rules! handle_navigation {
    ($self:expr, $delta_fn:expr) => {
        if $self.tabs.index == QUERIES_TAB {
            // Queries tab - use Top pane for navigation
            let len = $self.get_modal_query_result().map(|r| r.len()).unwrap_or(0);
            let current_row = *$self.selected_row.get(&PanePosition::Top).unwrap_or(&0);
            let new_row = $delta_fn(current_row, len);
            update_pane_state!($self, PanePosition::Top, new_row);
        } else {
            // Multi-pane tabs
            let len = $self.focused_pane_rows_len();
            let current_row = *$self.selected_row.get(&$self.focused_pane).unwrap_or(&0);
            let new_row = $delta_fn(current_row, len);
            update_pane_state!($self, $self.focused_pane, new_row);
        }
    };
}

// Macro to generate timing adjustment methods
macro_rules! timing_adjusters {
    ($(($fn_name:ident, $field:ident, $min:expr, $max:expr, $delta:expr)),*) => {
        $(
            pub fn $fn_name(&mut self) {
                self.timing_config.$field = (self.timing_config.$field as i32 + $delta).clamp($min, $max) as u32;
            }
        )*
    };
}

// Connection info for the top bar
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub version: Option<String>,
    pub tps: Option<f64>,                     // Transactions per second
    pub qps: Option<f64>,                     // Rows per second (from tup_returned)
    pub cache_hit_ratio: Option<f64>,         // Cache hit percentage
    pub db_size_mb: Option<f64>,              // Database size in MB
    pub total_connections: Option<i32>,       // Total connections
    pub replication_lag_seconds: Option<i32>, // Replication lag for replicas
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
            db_size_mb: None,
            total_connections: None,
            replication_lag_seconds: None,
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

// Multi-pane layout state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PanePosition {
    Top,         // Top pane (high row count queries)
    BottomLeft,  // Bottom left pane
    BottomRight, // Bottom right pane
}

impl PanePosition {
    pub fn all() -> &'static [PanePosition] {
        &[
            PanePosition::Top,
            PanePosition::BottomLeft,
            PanePosition::BottomRight,
        ]
    }

    pub fn next(&self) -> PanePosition {
        match self {
            PanePosition::Top => PanePosition::BottomLeft,
            PanePosition::BottomLeft => PanePosition::BottomRight,
            PanePosition::BottomRight => PanePosition::Top,
        }
    }

    pub fn previous(&self) -> PanePosition {
        match self {
            PanePosition::Top => PanePosition::BottomRight,
            PanePosition::BottomLeft => PanePosition::Top,
            PanePosition::BottomRight => PanePosition::BottomLeft,
        }
    }
}

// Enhanced App struct for multi-pane layout
pub struct App<'a> {
    pub title: &'a str,
    pub should_quit: bool,
    pub tabs: TabsState<'a>,

    // Multi-pane state
    pub query_results: HashMap<PredefinedQuery, QueryResult>,
    pub focused_pane: PanePosition,

    // UI state per pane (independent scrolling)
    pub table_scroll: HashMap<PanePosition, usize>,
    pub selected_row: HashMap<PanePosition, usize>,
    pub search_state: SearchState,

    // New UI features from TODO.md
    pub sort_col: usize,       // Current sort column
    pub sort_desc: bool,       // Sort direction
    pub help_modal_open: bool, // Help modal state

    // Connection info for top bar
    pub connection_info: ConnectionInfo,

    // Query modal (only for Queries tab)
    pub query_modal_open: bool,
    pub query_modal_index: usize,

    // Infrastructure
    pub query_registry: QueryRegistry,
    /// Runs every query (specs/Scheduler.tla): the app only says what each
    /// consumer shows, and at what refresh interval (`sync_wants`).
    runner: Runner<Consumer, Job, JobResult>,
    wanted: BTreeMap<Consumer, (Job, u32)>,
    limits: SessionLimits,
    // Configurable timing settings
    pub timing_config: pgtop_core::config::TimingConfig,
}

impl<'a> App<'a> {
    pub fn new(
        title: &'a str,
        dbclient: DbClient,
        remote_config: &pgtop_core::config::RemoteConfig,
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
            db_size_mb: None,
            total_connections: None,
            replication_lag_seconds: None,
        };
        // Initialize pane state
        let mut table_scroll = HashMap::new();
        let mut selected_row = HashMap::new();
        for pane in PanePosition::all() {
            table_scroll.insert(*pane, 0);
            selected_row.insert(*pane, 0);
        }

        let mut registry = QueryRegistry::new();
        crate::catalog::register_all(&mut registry);
        let runner = Runner::new(
            dbclient,
            &remote_config.limits,
            crate::jobs::exec(&registry),
        );

        App {
            title,
            should_quit: false,
            tabs: TabsState::new(TAB_TITLES.to_vec()),
            query_results: HashMap::new(),
            focused_pane: PanePosition::Top,
            table_scroll,
            selected_row,
            search_state: SearchState::default(),
            sort_col: 0,
            sort_desc: false,
            help_modal_open: false,
            connection_info,
            query_modal_open: false,
            query_modal_index: 0,
            query_registry: registry,
            runner,
            wanted: BTreeMap::new(),
            limits: remote_config.limits,
            timing_config: remote_config.timing.clone(),
        }
    }

    // Get the query for a specific pane in the current tab
    pub fn get_query_for_pane(&self, pane: PanePosition) -> Option<PredefinedQuery> {
        let queries = PredefinedQuery::pane_tab_queries(self.tabs.index)?;
        match pane {
            PanePosition::Top => Some(queries[0]),
            PanePosition::BottomLeft => Some(queries[1]),
            PanePosition::BottomRight => Some(queries[2]),
        }
    }

    /// What each consumer should show now, and how often.
    fn desired(&self) -> Vec<(Consumer, Option<(Job, u32)>)> {
        let mut desired: Vec<_> = PanePosition::all()
            .iter()
            .map(|&pane| {
                let query = self.get_query_for_pane(pane).map(Job::Query);
                (
                    Consumer::Pane(pane),
                    query.map(|q| (q, self.timing_config.query_refresh_seconds)),
                )
            })
            .collect();
        let pick = self
            .get_selected_modal_query()
            .filter(|_| !self.query_modal_open);
        let pick = pick.map(|q| (Job::Query(q), self.timing_config.query_refresh_seconds));
        desired.push((Consumer::Modal, pick));
        let stats = self.timing_config.stats_refresh_seconds;
        desired.push((Consumer::TopBar, Some((Job::TopBar, stats))));
        desired
    }

    /// Tell the scheduler what changed: a tab, a pick, a refresh interval.
    fn sync_wants(&mut self) {
        for (consumer, want) in self.desired() {
            if self.wanted.get(&consumer).copied() == want {
                continue;
            }
            let paced = want.map(|(job, secs)| {
                (
                    job,
                    pacing(Duration::from_secs(u64::from(secs)), &self.limits),
                )
            });
            let updates = self.runner.want(consumer, paced);
            self.apply(updates);
            match want {
                Some(want) => self.wanted.insert(consumer, want),
                None => self.wanted.remove(&consumer),
            };
        }
    }

    fn apply(&mut self, updates: Vec<Update<Job, JobResult>>) {
        for update in updates {
            match update {
                Update::Answered {
                    result: JobResult::Table(result),
                    query: Job::Query(query),
                    ..
                } => {
                    self.query_results.insert(query, result);
                    if self.search_state.is_active() {
                        self.recompute_search_results();
                    }
                }
                Update::Answered {
                    result: JobResult::TopBar(Ok(rows)),
                    ..
                } => {
                    if let Some(stats) = rows.first() {
                        crate::jobs::apply_top_bar(&mut self.connection_info, stats);
                    }
                }
                Update::TimedOut {
                    query: Job::Query(query),
                    ..
                } => {
                    let name = query.name().to_string();
                    let result = self.query_results.entry(query).or_insert_with(|| {
                        QueryResult::error("no answer before the deadline".to_string(), name)
                    });
                    result.note = Some("timed out");
                }
                _ => {}
            }
        }
    }

    /// Sync wants, collect what the scheduler delivered, and mark results
    /// older than three intervals as stale.
    pub fn poll_updates(&mut self) {
        self.sync_wants();
        let updates = self.runner.tick();
        self.apply(updates);
        for (&query, result) in self.query_results.iter_mut() {
            let stale = self.runner.freshness(Job::Query(query)) == Freshness::Stale;
            match (stale, result.note) {
                (true, None) => result.note = Some("stale"),
                (false, Some("stale")) => result.note = None,
                _ => {}
            }
        }
    }

    /// Whether a query is running on the server now (the status bar).
    pub fn queries_running(&self) -> bool {
        self.runner.in_flight() > 0
    }

    // Get result for focused pane
    pub fn get_focused_pane_result(&self) -> Option<&QueryResult> {
        if let Some(query) = self.get_query_for_pane(self.focused_pane) {
            self.query_results.get(&query)
        } else {
            None
        }
    }

    // Get result for specific pane
    pub fn get_pane_result(&self, pane: PanePosition) -> Option<&QueryResult> {
        if let Some(query) = self.get_query_for_pane(pane) {
            self.query_results.get(&query)
        } else {
            None
        }
    }

    pub fn focused_pane_rows_len(&self) -> usize {
        self.get_focused_pane_result().map(|r| r.len()).unwrap_or(0)
    }

    // Search functionality (much cleaner)
    pub fn recompute_search_results(&mut self) {
        // For now, just clear - would implement proper search logic here
        self.search_state.results.clear();
        self.search_state.cursor = 0;
    }

    // Tab navigation
    pub fn on_right(&mut self) {
        self.tabs.next();
        self.focused_pane = PanePosition::Top; // Reset to top pane
        self.reset_pane_scroll_states();
        self.search_state.clear();
    }

    pub fn on_left(&mut self) {
        self.tabs.previous();
        self.focused_pane = PanePosition::Top; // Reset to top pane
        self.reset_pane_scroll_states();
        self.search_state.clear();
    }

    // Pane navigation
    pub fn focus_next_pane(&mut self) {
        if self.tabs.index < QUERIES_TAB {
            // Only for Main, Activity, Stats tabs
            self.focused_pane = self.focused_pane.next();
        }
    }

    pub fn focus_previous_pane(&mut self) {
        if self.tabs.index < QUERIES_TAB {
            // Only for Main, Activity, Stats tabs
            self.focused_pane = self.focused_pane.previous();
        }
    }

    // Reset scroll states for all panes
    fn reset_pane_scroll_states(&mut self) {
        for pane in PanePosition::all() {
            self.table_scroll.insert(*pane, 0);
            self.selected_row.insert(*pane, 0);
        }
    }

    // Simplified key handling
    pub fn on_key_code(&mut self, code: KeyCode) {
        // Remove this line since queries is now handled per context

        if self.query_modal_open {
            let modal_queries = PredefinedQuery::modal_queries();
            match code {
                KeyCode::Char('j') | KeyCode::Down => {
                    if self.query_modal_index + 1 < modal_queries.len() {
                        self.query_modal_index += 1;
                    }
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    if self.query_modal_index > 0 {
                        self.query_modal_index -= 1;
                    }
                }
                KeyCode::Enter => {
                    let selected_query = modal_queries[self.query_modal_index];
                    self.query_modal_open = false;
                    self.tabs.index = QUERIES_TAB;
                    self.reset_pane_scroll_states();
                    self.search_state.clear();
                    // Show it loading, not an old result; the scheduler
                    // runs it once the modal has closed (sync_wants).
                    self.query_results.remove(&selected_query);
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
                self.query_modal_open = true;
                self.query_modal_index = 0;
                self.reset_pane_scroll_states();
            }
            KeyCode::Char('Q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Char('/') => {
                self.search_state.mode = true;
                self.search_state.input.clear();
            }
            KeyCode::Down => {
                handle_navigation!(self, |current: usize, len: usize| {
                    if current + 1 < len {
                        current + 1
                    } else {
                        current
                    }
                });
            }
            KeyCode::Up => {
                handle_navigation!(self, |current: usize, _len: usize| {
                    current.saturating_sub(1)
                });
            }
            KeyCode::PageDown => {
                handle_navigation!(self, |current: usize, len: usize| {
                    (current.saturating_add(10)).min(len.saturating_sub(1))
                });
            }
            KeyCode::PageUp => {
                handle_navigation!(self, |current: usize, _len: usize| {
                    current.saturating_sub(10)
                });
            }
            KeyCode::Home => {
                handle_navigation!(self, |_current: usize, _len: usize| 0);
            }
            KeyCode::End => {
                handle_navigation!(self, |_current: usize, len: usize| {
                    if len > 0 { len - 1 } else { 0 }
                });
            }
            // Pane navigation
            KeyCode::Tab => {
                self.focus_next_pane();
            }
            KeyCode::BackTab => {
                self.focus_previous_pane();
            }
            // New key bindings from TODO.md
            KeyCode::Char('s') => {
                // Next sort column
                let result = if self.tabs.index == QUERIES_TAB {
                    // Queries tab
                    self.get_modal_query_result()
                } else {
                    // Multi-pane tabs
                    self.get_focused_pane_result()
                };

                if let Some(result) = result {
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

    // Save timing settings to config when app quits
    pub fn save_timing_settings(
        &self,
        remote_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut config = pgtop_core::config::load_config()?;

        // Find and update the remote with the current timing settings
        if let Some(remote) = config.remotes.iter_mut().find(|r| r.name == remote_name) {
            remote.timing = self.timing_config.clone();
            pgtop_core::config::save_config(&config)?;
        }

        Ok(())
    }

    // Generate all timing adjustment methods using the macro
    timing_adjusters!(
        (
            increase_query_refresh_interval,
            query_refresh_seconds,
            1,
            60,
            1
        ),
        (
            decrease_query_refresh_interval,
            query_refresh_seconds,
            1,
            60,
            -1
        ),
        (
            increase_stats_refresh_interval,
            stats_refresh_seconds,
            1,
            120,
            1
        ),
        (
            decrease_stats_refresh_interval,
            stats_refresh_seconds,
            1,
            120,
            -1
        )
    );

    // Get the currently selected query for Queries tab modal
    pub fn get_selected_modal_query(&self) -> Option<PredefinedQuery> {
        if self.tabs.index == QUERIES_TAB {
            let modal_queries = PredefinedQuery::modal_queries();
            modal_queries.get(self.query_modal_index).copied()
        } else {
            None
        }
    }

    // For UI rendering - get result for modal query on Queries tab
    pub fn get_modal_query_result(&self) -> Option<&QueryResult> {
        if let Some(query) = self.get_selected_modal_query() {
            self.query_results.get(&query)
        } else {
            None
        }
    }
}
