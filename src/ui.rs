use crate::app::{App, PanePosition};
use crate::query_system::PredefinedQuery;
use pgtop_queries::types::FieldMetadata;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame,
};

// Column specification system as described in TODO.md
#[derive(Debug, Clone)]
pub enum ColumnKind {
    Text,
    Number,
    Bytes,
    Duration,
    Bool,
}

#[derive(Debug, Clone)]
pub struct ColumnSpec {
    pub name: &'static str,
    pub kind: ColumnKind,
    pub min: u16,         // hard minimum (chars)
    pub max: Option<u16>, // hard maximum before eliding
    pub weight: u16,      // flex units for leftover space
    pub _align_right: bool, // Reserved for future use
}

// Centralized cell formatting
pub struct CellFormatter;

impl CellFormatter {
    pub fn fmt(kind: &ColumnKind, raw: &str) -> String {
        match kind {
            ColumnKind::Bytes => {
                // Parse bytes and format with humansize
                raw.parse::<u64>()
                    .map(|bytes| {
                        if bytes == 0 {
                            "0 B".to_string()
                        } else if bytes < 1024 {
                            format!("{} B", bytes)
                        } else if bytes < 1024 * 1024 {
                            format!("{:.1} KB", bytes as f64 / 1024.0)
                        } else if bytes < 1024 * 1024 * 1024 {
                            format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
                        } else {
                            format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
                        }
                    })
                    .unwrap_or_else(|_| raw.to_string())
            }
            ColumnKind::Duration => {
                // Format duration strings (e.g., "00:01:23.456" or raw milliseconds)
                if raw.contains(':') {
                    // Already formatted duration
                    raw.to_string()
                } else if let Ok(millis) = raw.parse::<u64>() {
                    // Convert milliseconds to human readable
                    let seconds = millis / 1000;
                    let minutes = seconds / 60;
                    let hours = minutes / 60;
                    if hours > 0 {
                        format!("{}h {}m", hours, minutes % 60)
                    } else if minutes > 0 {
                        format!("{}m {}s", minutes, seconds % 60)
                    } else {
                        format!("{}s", seconds)
                    }
                } else {
                    raw.to_string()
                }
            }
            ColumnKind::Bool => match raw.to_lowercase().as_str() {
                "true" | "t" | "1" | "yes" | "y" => "✓".to_string(),
                "false" | "f" | "0" | "no" | "n" => "·".to_string(),
                _ => raw.to_string(),
            },
            ColumnKind::Number => {
                // Right-align numbers by adding padding in formatter if needed
                raw.to_string()
            }
            ColumnKind::Text => {
                // Elide middle for long text
                Self::elide_middle(raw, 64)
            }
        }
    }

    fn elide_middle(text: &str, max_len: usize) -> String {
        if text.len() <= max_len {
            text.to_string()
        } else if max_len <= 3 {
            "...".to_string()
        } else {
            let start_len = (max_len - 3) / 2;
            let end_len = max_len - 3 - start_len;
            let start: String = text.chars().take(start_len).collect();
            let end: String = text
                .chars()
                .rev()
                .take(end_len)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            format!("{}...{}", start, end)
        }
    }
}

// Constraint calculation for column layout
fn calculate_constraints(specs: &[ColumnSpec], total_width: u16) -> Vec<Constraint> {
    if specs.is_empty() {
        return vec![];
    }

    let fixed_sum: u16 = specs.iter().map(|c| c.min).sum();
    let flex_sum: u16 = specs.iter().map(|c| c.weight).sum::<u16>().max(1);
    let remaining = total_width.saturating_sub(fixed_sum);

    specs
        .iter()
        .map(|c| {
            let flex = (remaining as u32 * c.weight as u32 / flex_sum as u32) as u16;
            let width = c.min + flex;

            // Apply max constraint if specified
            let final_width = if let Some(max) = c.max {
                width.min(max)
            } else {
                width
            };

            Constraint::Length(final_width)
        })
        .collect()
}

// DataTable component with stateful selection and sorting
#[derive(Debug)]
pub struct DataTable<'a> {
    pub title: &'a str,
    pub specs: &'a [ColumnSpec],
    pub rows: Vec<Vec<String>>, // already formatted
    pub selected: Option<usize>,
    pub sort_col: usize,
    pub sort_desc: bool,
}

impl<'a> DataTable<'a> {
    pub fn new(title: &'a str, specs: &'a [ColumnSpec], rows: Vec<Vec<String>>) -> Self {
        Self {
            title,
            specs,
            rows,
            selected: None,
            sort_col: 0,
            sort_desc: false,
        }
    }

    pub fn with_selection(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub fn with_sort(mut self, sort_col: usize, sort_desc: bool) -> Self {
        self.sort_col = sort_col;
        self.sort_desc = sort_desc;
        self
    }

    pub fn render(&self, f: &mut Frame<'_>, area: Rect) {
        if self.specs.is_empty() || self.rows.is_empty() {
            let para = Paragraph::new("No data available")
                .block(Block::default().borders(Borders::ALL).title(self.title))
                .alignment(Alignment::Center);
            f.render_widget(para, area);
            return;
        }

        // Create header with sort indicators
        let headers: Vec<Cell> = self
            .specs
            .iter()
            .enumerate()
            .map(|(i, spec)| {
                let mut header_text = spec.name.to_string();
                if i == self.sort_col {
                    header_text.push_str(if self.sort_desc { " ▾" } else { " ▴" });
                }
                Cell::from(header_text).style(
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )
            })
            .collect();

        let header = Row::new(headers);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;

        let start = self
            .selected
            .unwrap_or(0)
            .saturating_sub(visible_rows / 2)
            .min(
                self.rows
                    .len()
                    .saturating_sub(visible_rows.min(self.rows.len())),
            );
        let end = (start + visible_rows).min(self.rows.len());

        // Create data rows with selection highlighting
        let data_rows = self.rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let cells: Vec<Cell> = row
                .iter()
                .enumerate()
                .map(|(_col_idx, cell)| {
                    let cell_widget = Cell::from(cell.as_str());
                    // Apply right alignment for numbers (note: ratatui doesn't support cell-level alignment)
                    // We'll handle this in the CellFormatter instead
                    cell_widget
                })
                .collect();

            let mut table_row = Row::new(cells);
            if Some(abs_index) == self.selected {
                table_row = table_row.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            table_row
        });

        // Calculate constraints
        let constraints = calculate_constraints(self.specs, area.width);

        let table = Table::new(data_rows, constraints)
            .header(header)
            .block(
                Block::default()
                    .title(Span::styled(
                        self.title,
                        Style::default()
                            .fg(Color::Magenta)
                            .add_modifier(Modifier::BOLD),
                    ))
                    .borders(Borders::ALL),
            )
            .column_spacing(1);

        f.render_widget(table, area);
    }
}

// Trait for types that can be rendered as table rows
pub trait TableRenderable: std::fmt::Debug {
    fn to_cells(&self) -> Vec<Cell<'_>>;
    fn field_metadata() -> &'static [FieldMetadata];

    // New method for column specifications
    fn column_specs() -> &'static [ColumnSpec] {
        // Default fallback - implementations should override this
        &[]
    }
}

// Add TableRenderable implementations for the types we use
impl TableRenderable for crate::pgutils::LockInfo {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.pid.to_string()),
            Cell::from(self.age.as_str()),
            Cell::from(self.usename.as_str()),
            Cell::from(self.query.as_str()),
            Cell::from(self.mode.as_str()),
            Cell::from(self.locktype.as_str()),
            Cell::from(self.granted.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::main::LockInfo::field_metadata()
    }

    fn column_specs() -> &'static [ColumnSpec] {
        &[
            ColumnSpec {
                name: "PID",
                kind: ColumnKind::Number,
                min: 6,
                max: Some(8),
                weight: 1,
_align_right: true,
            },
            ColumnSpec {
                name: "Age",
                kind: ColumnKind::Duration,
                min: 8,
                max: Some(12),
                weight: 2,
_align_right: false,
            },
            ColumnSpec {
                name: "User",
                kind: ColumnKind::Text,
                min: 8,
                max: Some(16),
                weight: 2,
_align_right: false,
            },
            ColumnSpec {
                name: "Query",
                kind: ColumnKind::Text,
                min: 20,
                max: Some(60),
                weight: 4,
_align_right: false,
            },
            ColumnSpec {
                name: "Mode",
                kind: ColumnKind::Text,
                min: 8,
                max: Some(16),
                weight: 2,
_align_right: false,
            },
            ColumnSpec {
                name: "Lock Type",
                kind: ColumnKind::Text,
                min: 10,
                max: Some(16),
                weight: 2,
_align_right: false,
            },
            ColumnSpec {
                name: "Granted",
                kind: ColumnKind::Bool,
                min: 7,
                max: Some(7),
                weight: 1,
_align_right: true,
            },
        ]
    }
}

impl TableRenderable for crate::pgutils::SchemaBySize {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.schema_name.as_str()),
            Cell::from(self.total_size.as_str()),
            Cell::from(self.total_size_bytes.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::stats::SchemaBySize::field_metadata()
    }

    fn column_specs() -> &'static [ColumnSpec] {
        &[
            ColumnSpec {
                name: "Schema",
                kind: ColumnKind::Text,
                min: 12,
                max: Some(20),
                weight: 3,
_align_right: false,
            },
            ColumnSpec {
                name: "Size",
                kind: ColumnKind::Text,
                min: 10,
                max: Some(15),
                weight: 2,
_align_right: true,
            },
            ColumnSpec {
                name: "Bytes",
                kind: ColumnKind::Bytes,
                min: 10,
                max: Some(15),
                weight: 2,
_align_right: true,
            },
        ]
    }
}

impl TableRenderable for crate::pgutils::ActiveConnections {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.datname.as_str()),
            Cell::from(self.usename.as_str()),
            Cell::from(self.client_addr.as_str()),
            Cell::from(self.application_name.as_str()),
            Cell::from(self.state.as_str()),
            Cell::from(self.query_start.as_str()),
            Cell::from(self.query.as_str()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::activity::ActiveConnections::field_metadata()
    }

    fn column_specs() -> &'static [ColumnSpec] {
        &[
            ColumnSpec { name: "Database", kind: ColumnKind::Text, min: 8, max: Some(16), weight: 2, _align_right: false },
            ColumnSpec { name: "User", kind: ColumnKind::Text, min: 8, max: Some(12), weight: 2, _align_right: false },
            ColumnSpec { name: "Client IP", kind: ColumnKind::Text, min: 12, max: Some(16), weight: 2, _align_right: false },
            ColumnSpec { name: "Application", kind: ColumnKind::Text, min: 10, max: Some(20), weight: 3, _align_right: false },
            ColumnSpec { name: "State", kind: ColumnKind::Text, min: 8, max: Some(12), weight: 2, _align_right: false },
            ColumnSpec { name: "Started", kind: ColumnKind::Text, min: 12, max: Some(20), weight: 3, _align_right: false },
            ColumnSpec { name: "Query", kind: ColumnKind::Text, min: 20, max: Some(60), weight: 4, _align_right: false },
        ]
    }
}

impl TableRenderable for crate::pgutils::DatabaseSizes {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.datname.as_str()),
            Cell::from(self.size_bytes.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::stats::DatabaseSizes::field_metadata()
    }

    fn column_specs() -> &'static [ColumnSpec] {
        &[
            ColumnSpec { name: "Database", kind: ColumnKind::Text, min: 12, max: Some(20), weight: 3, _align_right: false },
            ColumnSpec { name: "Size", kind: ColumnKind::Bytes, min: 10, max: Some(15), weight: 2, _align_right: true },
        ]
    }
}

impl TableRenderable for crate::pgutils::TableBloat {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.schema.as_str()),
            Cell::from(self.table.as_str()),
            Cell::from(self.live_bytes.to_string()),
            Cell::from(self.dead_bytes.to_string()),
            Cell::from(self.bloat_ratio.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::stats::TableBloat::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::LongRunningTransactions {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.datname.as_str()),
            Cell::from(self.pid.to_string()),
            Cell::from(self.usename.as_str()),
            Cell::from(self.state.as_str()),
            Cell::from(self.backend_xmin.as_str()),
            Cell::from(self.xact_start.as_str()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::activity::LongRunningTransactions::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::IdleInTransaction {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.datname.as_str()),
            Cell::from(self.pid.to_string()),
            Cell::from(self.usename.as_str()),
            Cell::from(self.application_name.as_str()),
            Cell::from(self.client_addr.as_str()),
            Cell::from(self.state.as_str()),
            Cell::from(self.xact_start.as_str()),
            Cell::from(self.query.as_str()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::activity::IdleInTransaction::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::SlowQueries {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.pid.to_string()),
            Cell::from(self.usename.as_str()),
            Cell::from(self.datname.as_str()),
            Cell::from(self.state.as_str()),
            Cell::from(self.query_start.as_str()),
            Cell::from(self.duration.as_str()),
            Cell::from(self.query.as_str()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::activity::SlowQueries::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::HighIoTables {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.table.as_str()),
            Cell::from(self.seq_scan.to_string()),
            Cell::from(self.idx_scan.to_string()),
            Cell::from(self.n_tup_ins.to_string()),
            Cell::from(self.n_tup_upd.to_string()),
            Cell::from(self.n_tup_del.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::activity::HighIoTables::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::TempFileUsage {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.datname.as_str()),
            Cell::from(self.pid.to_string()),
            Cell::from(self.usename.as_str()),
            Cell::from(self.query.as_str()),
            Cell::from(self.temp_files.to_string()),
            Cell::from(self.temp_bytes.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::activity::TempFileUsage::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::AutoVacuumStats {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.database_name.as_str()),
            Cell::from(self.schema_name.as_str()),
            Cell::from(self.table_name.as_str()),
            Cell::from(self.pid.to_string()),
            Cell::from(self.phase.as_str()),
            Cell::from(self.heap_blks_total.to_string()),
            Cell::from(self.heap_blks_scanned.to_string()),
            Cell::from(self.heap_blks_vacuumed.to_string()),
            Cell::from(self.index_vacuum_count.to_string()),
            Cell::from(self.dead_item_ids.to_string()),
            Cell::from(self.backend_start.to_rfc3339()),
            Cell::from(self.backend_age.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::stats::AutoVacuumStats::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::ConfigCheck {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.name.as_str()),
            Cell::from(self.current_value.as_str()),
            Cell::from(self.unit.as_str()),
            Cell::from(self.source.as_str()),
            Cell::from(self.pending_restart.to_string()),
            Cell::from(self.section.as_str()),
            Cell::from(self.note.as_str()),
            Cell::from(self.severity.as_str()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::stats::ConfigCheck::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::CheckpointStatsPg17 {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.checkpoints_timed.to_string()),
            Cell::from(self.checkpoints_requested.to_string()),
            Cell::from(self.checkpoint_write_time_ms.to_string()),
            Cell::from(self.checkpoint_sync_time_ms.to_string()),
            Cell::from(self.buffers_checkpoint.to_string()),
            Cell::from(self.stats_reset_epoch.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::stats::CheckpointStatsPg17::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::IndexBloat {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.index_name.as_str()),
            Cell::from(self.index_size_bytes.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::stats::IndexBloat::field_metadata()
    }
}

impl TableRenderable for crate::pgutils::ToastStats {
    fn to_cells(&self) -> Vec<Cell<'_>> {
        vec![
            Cell::from(self.schema_name.as_str()),
            Cell::from(self.table_name.as_str()),
            Cell::from(self.toast_schema.as_str()),
            Cell::from(self.toast_table_name.as_str()),
            Cell::from(self.toast_total_bytes.to_string()),
            Cell::from(self.toast_table_bytes.to_string()),
            Cell::from(self.toast_index_bytes.to_string()),
            Cell::from(self.toast_live_tuples.to_string()),
            Cell::from(self.toast_dead_tuples.to_string()),
            Cell::from(self.last_autovacuum.to_rfc3339()),
            Cell::from(self.last_vacuum.to_rfc3339()),
            Cell::from(self.last_analyze.to_rfc3339()),
            Cell::from(self.last_autoanalyze.to_rfc3339()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        pgtop_queries::queries::stats::ToastStats::field_metadata()
    }
}

// Much simpler rendering - no massive match statements!
pub fn draw(f: &mut Frame<'_>, app: &mut App) {
    let main_chunks = Layout::default()
        .constraints(
            [
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Min(0),
            ]
            .as_ref(),
        )
        .split(f.area());

    // Render top bar with cluster chrome
    render_top_bar(f, app, main_chunks[0]);

    // Render tabs
    let titles = app
        .tabs
        .titles
        .iter()
        .map(|t| Span::styled(*t, Style::default().fg(Color::Green)))
        .collect::<Vec<_>>();

    let mut tab_row = titles;
    tab_row.push(Span::styled(
        " [Q] Queries [?] Help [q] Quit",
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    ));

    let tabs = Tabs::new(tab_row)
        .block(Block::default().borders(Borders::ALL).title(app.title))
        .select(app.tabs.index);
    f.render_widget(tabs, main_chunks[1]);

    // Render current query data
    render_current_query(f, app, main_chunks[2]);

    // Render modal if open
    if app.query_modal_open {
        draw_query_modal(f, app);
    }

    // Render help modal if open
    if app.help_modal_open {
        draw_help_modal(f);
    }

    // Render search status
    if app.search_state.mode || app.search_state.is_active() {
        draw_search_status(f, app);
    }
}

fn render_current_query(f: &mut Frame<'_>, app: &App, area: Rect) {
    match app.tabs.index {
        0..=2 => {
            // Main, Activity, Stats tabs - 3-pane layout
            render_three_pane_layout(f, app, area);
        }
        3 => {
            // Queries tab - single pane modal query
            render_single_query_view(f, app, area);
        }
        _ => {
            // Fallback
            let para = Paragraph::new("Invalid tab")
                .block(Block::default().borders(Borders::ALL).title("Error"))
                .alignment(Alignment::Center);
            f.render_widget(para, area);
        }
    }
}

// Render the 3-pane layout for Main, Activity, Stats tabs
fn render_three_pane_layout(f: &mut Frame<'_>, app: &App, area: Rect) {
    // Split horizontally: top pane (60%) and bottom panes (40%)
    let main_split = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    // Top pane - high row count query
    render_pane(f, app, main_split[0], PanePosition::Top);

    // Split bottom section vertically: left (50%) and right (50%)
    let bottom_split = Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_split[1]);

    // Bottom left pane
    render_pane(f, app, bottom_split[0], PanePosition::BottomLeft);

    // Bottom right pane
    render_pane(f, app, bottom_split[1], PanePosition::BottomRight);
}

// Render a single pane with focus highlighting
fn render_pane(f: &mut Frame<'_>, app: &App, area: Rect, pane: PanePosition) {
    if let Some(query) = app.get_query_for_pane(pane) {
        if let Some(result) = app.get_pane_result(pane) {
            if let Some(error) = &result.error {
                // Render error
                let title = if app.focused_pane == pane {
                    format!("🔍 {} (ERROR)", result.query_name)
                } else {
                    format!("{} (ERROR)", result.query_name)
                };
                let para = Paragraph::new(format!("Error: {}", error))
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(title)
                            .border_style(if app.focused_pane == pane {
                                Style::default().fg(Color::Yellow)
                            } else {
                                Style::default().fg(Color::Gray)
                            }),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            } else {
                // Render table with focus indicator
                render_pane_table(f, app, area, result, query, pane);
            }
        } else {
            // Render loading state
            let loading_msg = app
                .query_registry
                .get_info(query)
                .map(|info| info.loading_message)
                .unwrap_or("Loading...");

            let title = if app.focused_pane == pane {
                format!("🔍 Loading...")
            } else {
                "Loading...".to_string()
            };

            let para = Paragraph::new(loading_msg)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(title)
                        .border_style(if app.focused_pane == pane {
                            Style::default().fg(Color::Yellow)
                        } else {
                            Style::default().fg(Color::Gray)
                        }),
                )
                .alignment(Alignment::Left);
            f.render_widget(para, area);
        }
    } else {
        // No query for this pane
        let para = Paragraph::new("No query assigned")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Empty")
                    .border_style(Style::default().fg(Color::DarkGray)),
            )
            .alignment(Alignment::Center);
        f.render_widget(para, area);
    }
}

// Render single query view for Queries tab
fn render_single_query_view(f: &mut Frame<'_>, app: &App, area: Rect) {
    if let Some(result) = app.get_modal_query_result() {
        if let Some(query) = app.get_selected_modal_query() {
            if let Some(error) = &result.error {
                // Render error
                let para = Paragraph::new(format!("Error: {}", error))
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(result.query_name.as_str()),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            } else if app.show_details {
                // Split view: table + detail pane
                let split = Layout::default()
                    .direction(ratatui::layout::Direction::Horizontal)
                    .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
                    .split(area);

                render_modern_table(f, app, split[0], result, query);

                let selected_row = *app.selected_row.get(&PanePosition::Top).unwrap_or(&0);
                let details_pane = DetailsPane::new(result, Some(selected_row));
                details_pane.render(f, split[1]);
            } else {
                // Full table view
                render_modern_table(f, app, area, result, query);
            }
        }
    } else {
        // No query selected or loading
        let para = Paragraph::new("Select a query with Q or wait for loading...")
            .block(Block::default().borders(Borders::ALL).title("Queries"))
            .alignment(Alignment::Center);
        f.render_widget(para, area);
    }
}

fn draw_query_modal(f: &mut Frame<'_>, app: &mut App) {
    let area = centered_rect(60, 60, f.area());
    let queries = PredefinedQuery::modal_queries();
    let window_size = 6;
    let total = queries.len();
    let sel = app.query_modal_index;

    // Calculate the visible window bounds
    let start = if total <= window_size {
        // All items fit in the window
        0
    } else if sel < window_size / 2 {
        // Near the beginning, show from start
        0
    } else if sel + window_size / 2 >= total {
        // Near the end, show last window_size items
        // Make sure we can always see the very last item
        total.saturating_sub(window_size)
    } else {
        // Center the selection
        sel - window_size / 2
    };

    let end = (start + window_size).min(total);

    let items: Vec<Line> = (start..end)
        .map(|i| {
            let q = &queries[i];
            let name = match q {
                PredefinedQuery::TableBloat => "Table Bloat",
                PredefinedQuery::IndexBloat => "Index Bloat",
                PredefinedQuery::ToastUsage => "Toast Usage",
                PredefinedQuery::TempFileUsage => "Temp File Usage",
                PredefinedQuery::ConfigCheck => "Config Check",
                PredefinedQuery::SchemaBySize => "Schema by Size",
                _ => "Unknown",
            };
            if i == sel {
                Line::from(vec![Span::styled(
                    format!("> {}", name),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )])
            } else {
                Line::from(vec![Span::raw(format!("  {}", name))])
            }
        })
        .collect();

    let title = format!(
        "Select Specialized Query ({}/{}) - showing {}-{}",
        sel + 1,
        total,
        start + 1,
        end
    );
    let para = Paragraph::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .alignment(Alignment::Left);
    f.render_widget(para, area);
}

fn draw_search_status(f: &mut Frame<'_>, app: &App) {
    let area = f.area();
    let y = area.y + area.height.saturating_sub(1);
    let status_area = Rect {
        x: area.x,
        y,
        width: area.width,
        height: 1,
    };

    let text = if app.search_state.mode {
        format!("/{}", app.search_state.input)
    } else {
        let total = app.search_state.results.len();
        let idx = if total > 0 {
            app.search_state.cursor + 1
        } else {
            0
        };
        format!("Search: '{}' {}/{}", app.search_state.input, idx, total)
    };

    let para = Paragraph::new(Line::from(vec![Span::styled(
        text,
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )]))
    .alignment(Alignment::Left);
    f.render_widget(para, status_area);
}

// Single-pane version for Queries tab
fn render_generic_table_single(
    f: &mut Frame<'_>,
    _app: &App,
    area: Rect,
    result: &crate::query_system::QueryResult,
    query_type: crate::query_system::PredefinedQuery,
    selected_row: usize,
) {
    // Use field metadata from the query to generate headers dynamically
    let headers: Vec<Cell> = result
        .field_metadata
        .iter()
        .map(|field| Cell::from(field.name))
        .collect();

    if headers.is_empty() {
        // Fallback if no metadata available
        let para = Paragraph::new("No data available")
            .block(Block::default().borders(Borders::ALL).title("No Data"))
            .alignment(Alignment::Center);
        f.render_widget(para, area);
        return;
    }

    let header = Row::new(headers);

    // Handle pagination
    let header_and_borders = 3;
    let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;

    // We need to dispatch to get the actual typed rows - this is the only type-specific part
    match query_type {
        crate::query_system::PredefinedQuery::LockInfo => {
            render_typed_rows_single::<crate::pgutils::LockInfo>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Lock Info",
            );
        }
        crate::query_system::PredefinedQuery::SchemaBySize => {
            render_typed_rows_single::<crate::pgutils::SchemaBySize>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Schema Sizes",
            );
        }
        crate::query_system::PredefinedQuery::ActiveConnections => {
            render_typed_rows_single::<crate::pgutils::ActiveConnections>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Active Connections",
            );
        }
        crate::query_system::PredefinedQuery::DatabaseSizes => {
            render_typed_rows_single::<crate::pgutils::DatabaseSizes>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Database Sizes",
            );
        }
        crate::query_system::PredefinedQuery::TableBloat => {
            render_typed_rows_single::<crate::pgutils::TableBloat>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Table Bloat",
            );
        }
        crate::query_system::PredefinedQuery::LongRunningTransactions => {
            render_typed_rows_single::<crate::pgutils::LongRunningTransactions>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Long Running Transactions",
            );
        }
        crate::query_system::PredefinedQuery::IdleInTransaction => {
            render_typed_rows_single::<crate::pgutils::IdleInTransaction>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Idle in Transaction",
            );
        }
        crate::query_system::PredefinedQuery::SlowQueries => {
            render_typed_rows_single::<crate::pgutils::SlowQueries>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Slow Queries",
            );
        }
        crate::query_system::PredefinedQuery::HighIOTables => {
            render_typed_rows_single::<crate::pgutils::HighIoTables>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "High IO Tables",
            );
        }
        crate::query_system::PredefinedQuery::TempFileUsage => {
            render_typed_rows_single::<crate::pgutils::TempFileUsage>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Temp File Usage",
            );
        }
        crate::query_system::PredefinedQuery::AutovacuumStats => {
            render_typed_rows_single::<crate::pgutils::AutoVacuumStats>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Autovacuum Stats",
            );
        }
        crate::query_system::PredefinedQuery::ConfigCheck => {
            render_typed_rows_single::<crate::pgutils::ConfigCheck>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Config Check",
            );
        }
        // BgWriterStats removed
        crate::query_system::PredefinedQuery::CheckpointStats => {
            render_typed_rows_single::<crate::pgutils::CheckpointStatsPg17>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Checkpoint Stats",
            );
        }
        crate::query_system::PredefinedQuery::IndexBloat => {
            render_typed_rows_single::<crate::pgutils::IndexBloat>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Index Bloat",
            );
        }
        crate::query_system::PredefinedQuery::ToastUsage => {
            render_typed_rows_single::<crate::pgutils::ToastStats>(
                f,
                area,
                result,
                header,
                visible_rows,
                selected_row,
                "Toast Usage",
            );
        }
    }
}

// Render table for a specific pane
fn render_pane_table(
    f: &mut Frame<'_>,
    app: &App,
    area: Rect,
    result: &crate::query_system::QueryResult,
    query_type: crate::query_system::PredefinedQuery,
    pane: PanePosition,
) {
    // Get scroll and selection state for this pane
    let table_scroll = *app.table_scroll.get(&pane).unwrap_or(&0);
    let selected_row = *app.selected_row.get(&pane).unwrap_or(&0);
    let is_focused = app.focused_pane == pane;

    // Use field metadata from the query to generate headers dynamically
    let headers: Vec<Cell> = result
        .field_metadata
        .iter()
        .enumerate()
        .map(|(i, field)| {
            let mut header_text = field.name.to_string();
            if is_focused && i == app.sort_col {
                header_text.push_str(if app.sort_desc { " ▾" } else { " ▴" });
            }
            Cell::from(header_text).style(
                Style::default()
                    .fg(if is_focused {
                        Color::Yellow
                    } else {
                        Color::White
                    })
                    .add_modifier(Modifier::BOLD),
            )
        })
        .collect();

    if headers.is_empty() {
        // Fallback if no metadata available
        let title = if is_focused {
            format!("🔍 {}", result.query_name)
        } else {
            result.query_name.clone()
        };
        let para = Paragraph::new("No data available")
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(title)
                    .border_style(if is_focused {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default().fg(Color::Gray)
                    }),
            )
            .alignment(Alignment::Center);
        f.render_widget(para, area);
        return;
    }

    let header = Row::new(headers);

    // Handle pagination
    let header_and_borders = 3;
    let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;

    // Dispatch to render typed rows
    render_typed_rows_for_pane(
        f,
        app,
        area,
        result,
        query_type,
        header,
        visible_rows,
        table_scroll,
        selected_row,
        is_focused,
    );
}

fn render_typed_rows_for_pane(
    f: &mut Frame<'_>,
    _app: &App,
    area: Rect,
    result: &crate::query_system::QueryResult,
    query_type: crate::query_system::PredefinedQuery,
    header: Row,
    visible_rows: usize,
    table_scroll: usize,
    selected_row: usize,
    is_focused: bool,
) {
    // Dispatch to get the actual typed rows
    match query_type {
        crate::query_system::PredefinedQuery::LockInfo => {
            render_typed_rows::<crate::pgutils::LockInfo>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "Lock Info",
            );
        }
        crate::query_system::PredefinedQuery::ActiveConnections => {
            render_typed_rows::<crate::pgutils::ActiveConnections>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "Active Connections",
            );
        }
        crate::query_system::PredefinedQuery::DatabaseSizes => {
            render_typed_rows::<crate::pgutils::DatabaseSizes>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "Database Sizes",
            );
        }
        crate::query_system::PredefinedQuery::SlowQueries => {
            render_typed_rows::<crate::pgutils::SlowQueries>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "Slow Queries",
            );
        }
        crate::query_system::PredefinedQuery::LongRunningTransactions => {
            render_typed_rows::<crate::pgutils::LongRunningTransactions>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "Long Running Transactions",
            );
        }
        crate::query_system::PredefinedQuery::IdleInTransaction => {
            render_typed_rows::<crate::pgutils::IdleInTransaction>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "Idle in Transaction",
            );
        }
        crate::query_system::PredefinedQuery::HighIOTables => {
            render_typed_rows::<crate::pgutils::HighIoTables>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "High IO Tables",
            );
        }
        crate::query_system::PredefinedQuery::CheckpointStats => {
            render_typed_rows::<crate::pgutils::CheckpointStatsPg17>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "Checkpoint Stats",
            );
        }
        crate::query_system::PredefinedQuery::AutovacuumStats => {
            render_typed_rows::<crate::pgutils::AutoVacuumStats>(
                f,
                area,
                result,
                header,
                visible_rows,
                table_scroll,
                selected_row,
                is_focused,
                "Autovacuum Stats",
            );
        }
        // Add other query types as needed
        _ => {
            // Fallback for unimplemented queries
            let title = if is_focused {
                format!("🔍 {} (not implemented)", result.query_name)
            } else {
                format!("{} (not implemented)", result.query_name)
            };
            let para = Paragraph::new("Query rendering not implemented")
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(title)
                        .border_style(if is_focused {
                            Style::default().fg(Color::Yellow)
                        } else {
                            Style::default().fg(Color::Gray)
                        }),
                )
                .alignment(Alignment::Center);
            f.render_widget(para, area);
        }
    }
}

fn render_typed_rows<T: TableRenderable + Clone + 'static>(
    f: &mut Frame<'_>,
    area: Rect,
    result: &crate::query_system::QueryResult,
    header: Row,
    visible_rows: usize,
    table_scroll: usize,
    selected_row: usize,
    is_focused: bool,
    title: &str,
) {
    if let Some(rows) = result.get_rows::<T>() {
        let start = table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());

            if is_focused && selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            } else if selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::DarkGray));
            }
            r
        });

        // Generate constraints based on field count
        let field_count = result.field_metadata.len();
        let constraints = if field_count <= 3 {
            vec![Constraint::Min(20); field_count]
        } else if field_count <= 6 {
            vec![Constraint::Length(15); field_count]
        } else {
            vec![Constraint::Length(10); field_count]
        };

        let display_title = if is_focused {
            format!("🔍 {}", title)
        } else {
            title.to_string()
        };

        let table = Table::new(data_rows, constraints)
            .header(header)
            .block(
                Block::default()
                    .title(Span::styled(
                        display_title,
                        Style::default()
                            .fg(if is_focused {
                                Color::Magenta
                            } else {
                                Color::White
                            })
                            .add_modifier(Modifier::BOLD),
                    ))
                    .borders(Borders::ALL)
                    .border_style(if is_focused {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default().fg(Color::Gray)
                    }),
            )
            .column_spacing(1);

        f.render_widget(table, area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    let vertical = popup_layout[1];
    let popup_layout = Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical);
    popup_layout[1]
}

// Detail pane component
pub struct DetailsPane<'a> {
    query_result: &'a crate::query_system::QueryResult,
    selected_row: Option<usize>,
}

impl<'a> DetailsPane<'a> {
    pub fn new(
        query_result: &'a crate::query_system::QueryResult,
        selected_row: Option<usize>,
    ) -> Self {
        Self {
            query_result,
            selected_row,
        }
    }

    pub fn render(&self, f: &mut Frame<'_>, area: Rect) {
        let content = if let Some(row_idx) = self.selected_row {
            if row_idx < self.query_result.len() {
                // Show detailed information for the selected row
                let mut details = vec![Line::from("Selected Row Details:"), Line::from("")];

                // Add field-by-field details
                for (_i, field) in self.query_result.field_metadata.iter().enumerate() {
                    details.push(Line::from(vec![
                        Span::styled(
                            format!("{}: ", field.name),
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::from("..."), // Would need to get actual row data here
                    ]));
                }

                details
            } else {
                vec![Line::from("No row selected")]
            }
        } else {
            vec![
                Line::from("No row selected"),
                Line::from(""),
                Line::from("Use ↑↓ to select a row"),
                Line::from("Press Enter to toggle this pane"),
            ]
        };

        let para = Paragraph::new(content)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Details")
                    .title_style(
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
            )
            .wrap(ratatui::widgets::Wrap { trim: true })
            .alignment(Alignment::Left);

        f.render_widget(para, area);
    }
}

// Help modal component
pub fn draw_help_modal(f: &mut Frame<'_>) {
    let area = centered_rect(70, 80, f.area());

    let help_text = vec![
        Line::from(vec![Span::styled(
            "pgtop Help - Multi-Pane Layout",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Tab Layout:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from("  Main        ActiveConns | Lock/DB Sizes"),
        Line::from("  Activity    SlowQueries | LongTx/IdleTx"),
        Line::from("  Stats       HighIO      | Checkpoint/Vacuum"),
        Line::from("  Queries     Specialized queries (modal)"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Navigation:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from("  ←→          Switch tabs"),
        Line::from("  Tab         Next pane (Main/Activity/Stats)"),
        Line::from("  Shift+Tab   Previous pane"),
        Line::from("  ↑↓          Move selection in focused pane"),
        Line::from("  PgUp/PgDn   Page up/down in focused pane"),
        Line::from("  Home/End    Go to start/end in focused pane"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Search & Filter:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from("  /           Start search in focused pane"),
        Line::from("  Enter       Commit search"),
        Line::from("  Esc         Clear search"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Sorting:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from("  s           Next column in focused pane"),
        Line::from("  S           Toggle asc/desc in focused pane"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Views:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from("  Enter       Toggle detail pane (Queries tab)"),
        Line::from("  Q           Specialized query selector"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Timing:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from("  +/-         Query refresh ±1s"),
        Line::from("  =/_         Stats refresh ±1s"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Other:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from("  ?           Show/hide this help"),
        Line::from("  q           Quit"),
        Line::from("  Esc         Close modals"),
    ];

    let para = Paragraph::new(help_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Help")
                .title_style(
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
        )
        .alignment(Alignment::Left);

    f.render_widget(para, area);
}

// Top bar with cluster chrome
fn render_top_bar(f: &mut Frame<'_>, app: &App, area: Rect) {
    let conn = &app.connection_info;

    // Build the status line with connection info and live stats
    let mut spans = vec![Span::styled(
        format!(
            "{}@{}:{}/{}",
            conn.user, conn.host, conn.port, conn.database
        ),
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )];

    if let Some(version) = &conn.version {
        spans.push(Span::styled(
            format!(" | PG {}", version),
            Style::default().fg(Color::Green),
        ));
    }

    // Add live stats if available
    if let Some(tps) = conn.tps {
        spans.push(Span::styled(
            format!(" | TPS: {:.1}", tps),
            Style::default().fg(Color::Yellow),
        ));
    }

    if let Some(qps) = conn.qps {
        spans.push(Span::styled(
            format!(" | QPS: {:.1}", qps),
            Style::default().fg(Color::Yellow),
        ));
    }

    if let Some(cache_hit) = conn.cache_hit_ratio {
        let color = if cache_hit > 95.0 {
            Color::Green
        } else if cache_hit > 85.0 {
            Color::Yellow
        } else {
            Color::Red
        };
        spans.push(Span::styled(
            format!(" | Cache: {:.1}%", cache_hit),
            Style::default().fg(color),
        ));
    }

    if let Some(wal_rate) = conn.wal_mb_per_sec {
        spans.push(Span::styled(
            format!(" | WAL: {:.1} MB/s", wal_rate),
            Style::default().fg(Color::Magenta),
        ));
    }

    // Add timing information
    spans.push(Span::styled(
        format!(
            " | Q:{}s S:{}s",
            app.timing_config.query_refresh_seconds, app.timing_config.stats_refresh_seconds
        ),
        Style::default().fg(Color::Gray),
    ));

    let status_line = Paragraph::new(Line::from(spans))
        .style(Style::default().bg(Color::DarkGray))
        .alignment(Alignment::Left);

    f.render_widget(status_line, area);
}

// Modern table rendering using DataTable and ColumnSpec
fn render_modern_table(
    f: &mut Frame<'_>,
    app: &App,
    area: Rect,
    result: &crate::query_system::QueryResult,
    query_type: crate::query_system::PredefinedQuery,
) {
    // This is used for the Queries tab single-pane view
    let selected_row = *app.selected_row.get(&PanePosition::Top).unwrap_or(&0);

    // Dispatch to get column specs for this query type
    let specs = get_column_specs_for_query(query_type);

    if specs.is_empty() {
        // Fallback to old rendering if no specs available
        render_generic_table_single(f, app, area, result, query_type, selected_row);
        return;
    }

    // Convert rows to formatted strings using CellFormatter
    let formatted_rows = match query_type {
        crate::query_system::PredefinedQuery::LockInfo => {
            if let Some(rows) = result.get_rows::<crate::pgutils::LockInfo>() {
                rows.iter()
                    .map(|row| {
                        vec![
                            CellFormatter::fmt(&specs[0].kind, &row.pid.to_string()),
                            CellFormatter::fmt(&specs[1].kind, &row.age),
                            CellFormatter::fmt(&specs[2].kind, &row.usename),
                            CellFormatter::fmt(&specs[3].kind, &row.query),
                            CellFormatter::fmt(&specs[4].kind, &row.mode),
                            CellFormatter::fmt(&specs[5].kind, &row.locktype),
                            CellFormatter::fmt(&specs[6].kind, &row.granted.to_string()),
                        ]
                    })
                    .collect::<Vec<Vec<String>>>()
            } else {
                vec![]
            }
        }
        crate::query_system::PredefinedQuery::SchemaBySize => {
            if let Some(rows) = result.get_rows::<crate::pgutils::SchemaBySize>() {
                rows.iter()
                    .map(|row| {
                        vec![
                            CellFormatter::fmt(&specs[0].kind, &row.schema_name),
                            CellFormatter::fmt(&specs[1].kind, &row.total_size),
                            CellFormatter::fmt(&specs[2].kind, &row.total_size_bytes.to_string()),
                        ]
                    })
                    .collect::<Vec<Vec<String>>>()
            } else {
                vec![]
            }
        }
        crate::query_system::PredefinedQuery::ActiveConnections => {
            if let Some(rows) = result.get_rows::<crate::pgutils::ActiveConnections>() {
                rows.iter()
                    .map(|row| {
                        vec![
                            CellFormatter::fmt(&specs[0].kind, &row.datname),
                            CellFormatter::fmt(&specs[1].kind, &row.usename),
                            CellFormatter::fmt(&specs[2].kind, &row.client_addr),
                            CellFormatter::fmt(&specs[3].kind, &row.application_name),
                            CellFormatter::fmt(&specs[4].kind, &row.state),
                            CellFormatter::fmt(&specs[5].kind, &row.query_start),
                            CellFormatter::fmt(&specs[6].kind, &row.query),
                        ]
                    })
                    .collect::<Vec<Vec<String>>>()
            } else {
                vec![]
            }
        }
        crate::query_system::PredefinedQuery::DatabaseSizes => {
            if let Some(rows) = result.get_rows::<crate::pgutils::DatabaseSizes>() {
                rows.iter()
                    .map(|row| {
                        vec![
                            CellFormatter::fmt(&specs[0].kind, &row.datname),
                            CellFormatter::fmt(&specs[1].kind, &row.size_bytes.to_string()),
                        ]
                    })
                    .collect::<Vec<Vec<String>>>()
            } else {
                vec![]
            }
        }
        // For other queries, fallback to old rendering for now
        _ => {
            render_generic_table_single(f, app, area, result, query_type, selected_row);
            return;
        }
    };

    // Create and render DataTable
    let data_table = DataTable::new(&result.query_name, specs, formatted_rows)
        .with_selection(Some(selected_row))
        .with_sort(app.sort_col, app.sort_desc);

    data_table.render(f, area);
}

// Helper function to get column specs for different query types
fn get_column_specs_for_query(
    query_type: crate::query_system::PredefinedQuery,
) -> &'static [ColumnSpec] {
    match query_type {
        crate::query_system::PredefinedQuery::LockInfo => crate::pgutils::LockInfo::column_specs(),
        crate::query_system::PredefinedQuery::SchemaBySize => crate::pgutils::SchemaBySize::column_specs(),
        crate::query_system::PredefinedQuery::ActiveConnections => crate::pgutils::ActiveConnections::column_specs(),
        crate::query_system::PredefinedQuery::DatabaseSizes => crate::pgutils::DatabaseSizes::column_specs(),
        // For other queries without column specs, use simplified rendering
        _ => &[],
    }
}

// Single-pane version of render_typed_rows for Queries tab
fn render_typed_rows_single<T: TableRenderable + Clone + 'static>(
    f: &mut Frame<'_>,
    area: Rect,
    result: &crate::query_system::QueryResult,
    header: Row,
    visible_rows: usize,
    selected_row: usize,
    title: &str,
) {
    if let Some(rows) = result.get_rows::<T>() {
        let start = selected_row
            .saturating_sub(visible_rows / 2)
            .min(rows.len().saturating_sub(visible_rows.min(rows.len())));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());

            if selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        // Generate constraints based on field count
        let field_count = result.field_metadata.len();
        let constraints = if field_count <= 3 {
            vec![Constraint::Min(20); field_count]
        } else if field_count <= 6 {
            vec![Constraint::Length(15); field_count]
        } else {
            vec![Constraint::Length(10); field_count]
        };

        let table = Table::new(data_rows, constraints)
            .header(header)
            .block(
                Block::default()
                    .title(Span::styled(
                        title,
                        Style::default()
                            .fg(Color::Magenta)
                            .add_modifier(Modifier::BOLD),
                    ))
                    .borders(Borders::ALL),
            )
            .column_spacing(1);

        f.render_widget(table, area);
    }
}
