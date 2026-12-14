use crate::jobs::{Consumer, Job, JobResult};
use crate::layout::{Layout, Tab};
use crate::query_system::{PredefinedQuery, QueryRegistry, QueryResult};
use crate::state::{ConnectionInfo, SearchState, TabsState};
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
        if $self.on_queries_tab() {
            // Queries tab: one table, navigated as pane 0
            let len = $self.get_modal_query_result().map(|r| r.len()).unwrap_or(0);
            let current_row = *$self.selected_row.get(&0).unwrap_or(&0);
            let new_row = $delta_fn(current_row, len);
            update_pane_state!($self, 0, new_row);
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

pub struct App<'a> {
    pub title: &'a str,
    pub should_quit: bool,
    pub tabs: TabsState,
    /// The pane tabs (`crate::layout`); the Queries tab follows them.
    pub layout: Layout,

    // Multi-pane state
    pub query_results: HashMap<PredefinedQuery, QueryResult>,
    /// A pane of the current tab, by its index in the tab's layout.
    pub focused_pane: usize,

    // UI state per pane (independent scrolling)
    pub table_scroll: HashMap<usize, usize>,
    pub selected_row: HashMap<usize, usize>,
    pub search_state: SearchState,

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
    // Layout mode (#38, `crate::layout_mode`)
    pub mode: crate::layout_mode::Mode,
    pub keys: crate::keys::LayoutKeys,
    /// The layout's name, offered when saving it.
    pub layout_name: String,
    pub layouts_dir: std::path::PathBuf,
    /// One line for the user (a layout saved, an edit refused) until the
    /// next key.
    pub notice: Option<String>,
    /// Where the panes were last drawn, and the border the mouse drags.
    pub pane_area: ratatui::layout::Rect,
    pub grab: Option<crate::mouse::Grab>,
    pub rates: crate::rates::RateState,
}

impl<'a> App<'a> {
    pub fn new(
        title: &'a str,
        dbclient: DbClient,
        remote_config: &pgtop_core::config::RemoteConfig,
        layout: Layout,
    ) -> App<'a> {
        let connection_info = ConnectionInfo {
            host: remote_config.host.clone(),
            port: remote_config.port,
            database: remote_config.database.clone(),
            user: remote_config.user.clone(),
            ..ConnectionInfo::default()
        };
        let titles = tab_titles(&layout);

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
            tabs: TabsState::new(titles),
            layout,
            query_results: HashMap::new(),
            focused_pane: 0,
            table_scroll: HashMap::new(),
            selected_row: HashMap::new(),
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
            mode: crate::layout_mode::Mode::Normal,
            keys: crate::keys::LayoutKeys::default(),
            layout_name: "default".to_string(),
            layouts_dir: pgtop_core::layout::dir().unwrap_or_default(),
            notice: None,
            pane_area: ratatui::layout::Rect::default(),
            grab: None,
            rates: crate::rates::RateState::default(),
        }
    }

    /// The Queries tab: the one after the layout's tabs.
    pub fn on_queries_tab(&self) -> bool {
        self.tabs.index == self.layout.tabs.len()
    }

    /// The current tab's layout; none on the Queries tab.
    pub fn current_tab(&self) -> Option<&Tab> {
        self.layout.tabs.get(self.tabs.index)
    }

    pub fn get_query_for_pane(&self, pane: usize) -> Option<PredefinedQuery> {
        Some(self.current_tab()?.panes.get(pane)?.query)
    }

    /// What each consumer should show now, and how often. Panes sharing a
    /// query share its run, at the shortest interval any of them asks for.
    fn desired(&self) -> Vec<(Consumer, Option<(Job, u32)>)> {
        let base = self.timing_config.query_refresh_seconds;
        let panes = self
            .current_tab()
            .map(|t| t.panes.as_slice())
            .unwrap_or(&[]);
        let every = |query: PredefinedQuery| {
            panes
                .iter()
                .filter(|p| p.query == query)
                .map(|p| p.refresh_seconds.unwrap_or(base))
                .min()
                .unwrap_or(base)
        };
        let mut desired: Vec<_> = panes
            .iter()
            .enumerate()
            .map(|(i, p)| {
                (
                    Consumer::Pane(i),
                    Some((Job::Query(p.query), every(p.query))),
                )
            })
            .collect();
        // Panes of the last tab that this one doesn't have.
        for consumer in self.wanted.keys() {
            if let Consumer::Pane(i) = consumer
                && *i >= panes.len()
            {
                desired.push((*consumer, None));
            }
        }
        let pick = self
            .get_selected_modal_query()
            .filter(|_| !self.query_modal_open);
        desired.push((Consumer::Modal, pick.map(|q| (Job::Query(q), base))));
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
                    taken_at,
                } => {
                    self.rates.answered(query, &result, taken_at);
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
        let views = self.rates.views.iter_mut();
        for (&query, result) in self.query_results.iter_mut().chain(views) {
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
        self.get_pane_result(self.focused_pane)
    }

    // Get result for specific pane
    /// A pane's result: its rates if `r` turned them on (`crate::rates`).
    pub fn get_pane_result(&self, pane: usize) -> Option<&QueryResult> {
        let query = self.get_query_for_pane(pane)?;
        let rates = self.rates.shown(query);
        rates.or_else(|| self.query_results.get(&query))
    }

    pub fn focused_pane_rows_len(&self) -> usize {
        self.get_focused_pane_result().map(|r| r.len()).unwrap_or(0)
    }

    pub fn recompute_search_results(&mut self) {
        // For now, just clear - would implement proper search logic here
        self.search_state.results.clear();
        self.search_state.cursor = 0;
    }

    // Tab navigation
    pub fn on_right(&mut self) {
        self.tabs.next();
        self.focused_pane = 0;
        self.reset_pane_scroll_states();
        self.search_state.clear();
    }

    pub fn on_left(&mut self) {
        self.tabs.previous();
        self.focused_pane = 0;
        self.reset_pane_scroll_states();
        self.search_state.clear();
    }

    // Pane navigation
    /// Show `layout` from now on, keeping the tab and pane where they
    /// still exist.
    pub fn set_layout(&mut self, layout: Layout) {
        self.tabs.titles = tab_titles(&layout);
        self.layout = layout;
        self.tabs.index = self.tabs.index.min(self.layout.tabs.len());
        self.focused_pane = self.focused_pane.min(self.pane_count().saturating_sub(1));
    }

    pub fn pane_count(&self) -> usize {
        self.current_tab().map_or(0, |t| t.panes.len())
    }

    pub fn focus_next_pane(&mut self) {
        let count = self.pane_count();
        if count > 0 {
            self.focused_pane = (self.focused_pane + 1) % count;
        }
    }

    pub fn focus_previous_pane(&mut self) {
        let count = self.pane_count();
        if count > 0 {
            self.focused_pane = (self.focused_pane + count - 1) % count;
        }
    }

    // Reset scroll states for all panes
    fn reset_pane_scroll_states(&mut self) {
        self.table_scroll.clear();
        self.selected_row.clear();
    }

    pub fn on_key_code(&mut self, code: KeyCode) {
        self.notice = None;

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
                    self.tabs.index = self.layout.tabs.len();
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
        let enter = KeyCode::Char(self.keys.key(crate::keys::Action::EnterLayoutMode));
        if !self.mode.is_normal() || code == enter {
            return crate::layout_mode::on_key(self, code);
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
            KeyCode::Char('s') => {
                // Next sort column
                let result = if self.on_queries_tab() {
                    self.get_modal_query_result()
                } else {
                    self.get_focused_pane_result()
                };

                if let Some(result) = result {
                    let max_cols = result.field_metadata.len();
                    if max_cols > 0 {
                        self.sort_col = (self.sort_col + 1) % max_cols;
                    }
                }
            }
            KeyCode::Char('S') => self.sort_desc = !self.sort_desc,
            KeyCode::Char('r') => {
                let query = self.get_query_for_pane(self.focused_pane);
                self.notice = query.map(|q| self.rates.toggle(q));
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
        if self.on_queries_tab() {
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

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;

/// The tab bar: the layout's tabs, then Queries.
fn tab_titles(layout: &Layout) -> Vec<String> {
    let mut titles: Vec<String> = layout.tabs.iter().map(|t| t.title.clone()).collect();
    titles.push("Queries".to_string());
    titles
}
