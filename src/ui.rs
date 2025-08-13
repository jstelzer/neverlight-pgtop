use crate::app::App;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame,
};

use crate::app::PredefinedQuery;
use clorinde::types::FieldMetadata;

// Configuration for table rendering behavior
#[derive(Default)]
struct TableConfig {
    title: String,
    loading_message: String,
    supports_search: bool,
    supports_selection: bool,
    column_widths: Vec<u16>,
}

impl TableConfig {
    fn new(title: &str, loading_message: &str) -> Self {
        Self {
            title: title.to_string(),
            loading_message: loading_message.to_string(),
            supports_search: false,
            supports_selection: false,
            column_widths: Vec::new(),
        }
    }

    fn with_search(mut self) -> Self {
        self.supports_search = true;
        self
    }

    fn with_selection(mut self) -> Self {
        self.supports_selection = true;
        self
    }

    fn with_column_widths(mut self, widths: Vec<u16>) -> Self {
        self.column_widths = widths;
        self
    }
}

// Trait for types that can be rendered as table rows
trait TableRenderable: std::fmt::Debug {
    fn to_cells(&self) -> Vec<Cell<'_>>;
    fn field_metadata() -> &'static [FieldMetadata];
}

// Generic table rendering function that handles all the repetitive patterns
fn render_data_table<T: TableRenderable>(
    f: &mut Frame,
    app: &App,
    area: Rect,
    data: &Option<Vec<T>>,
    config: TableConfig,
) {
    if let Some(rows) = data {
        // Generate header from field metadata
        let header = Row::new(
            T::field_metadata()
                .iter()
                .map(|meta| Cell::from(meta.name))
                .collect::<Vec<_>>(),
        );

        // Handle search filtering if supported
        let indices: Vec<usize> = if config.supports_search && !app.search_input.is_empty() {
            app.search_results.clone()
        } else {
            (0..rows.len()).collect()
        };

        // Pagination logic
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let max_start = indices.len().saturating_sub(visible_rows);
        let start = app.table_scroll.min(max_start);
        let end = (start + visible_rows).min(indices.len());

        // Generate data rows with styling
        let selected_abs = Some(app.selected_row);
        let current_match = if !app.search_input.is_empty() && !app.search_results.is_empty() {
            app.search_results.get(app.search_cursor).copied()
        } else {
            None
        };

        let data_rows = indices[start..end].iter().map(|&i| {
            let row = &rows[i];
            let mut r = Row::new(row.to_cells());

            // Apply styling for selection and search highlighting
            if config.supports_selection && selected_abs == Some(i) {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            } else if config.supports_search && current_match == Some(i) {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Yellow));
            }
            r
        });

        // Determine column constraints
        let constraints = if config.column_widths.is_empty() {
            vec![Constraint::Length(16); T::field_metadata().len()]
        } else {
            config
                .column_widths
                .into_iter()
                .map(Constraint::Length)
                .collect()
        };

        let table = Table::new(data_rows, constraints)
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    &config.title,
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(2)
            .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

        f.render_widget(table, area);
    } else {
        let para = Paragraph::new(config.loading_message.as_str())
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(config.title.as_str()),
            )
            .alignment(Alignment::Left);
        f.render_widget(para, area);
    }
}

// Implementations of TableRenderable for each query type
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
        clorinde::queries::main::LockInfo::field_metadata()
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
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        clorinde::queries::stats::ConfigCheck::field_metadata()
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
            Cell::from(self.last_autovacuum.to_string()),
            Cell::from(self.last_vacuum.to_string()),
            Cell::from(self.last_analyze.to_string()),
            Cell::from(self.last_autoanalyze.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        clorinde::queries::stats::ToastStats::field_metadata()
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
        clorinde::queries::stats::IndexBloat::field_metadata()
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
        clorinde::queries::activity::SlowQueries::field_metadata()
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
        clorinde::queries::stats::DatabaseSizes::field_metadata()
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
        clorinde::queries::activity::ActiveConnections::field_metadata()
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
        clorinde::queries::activity::HighIoTables::field_metadata()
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
        clorinde::queries::activity::IdleInTransaction::field_metadata()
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
        clorinde::queries::activity::LongRunningTransactions::field_metadata()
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
        clorinde::queries::stats::TableBloat::field_metadata()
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
        clorinde::queries::activity::TempFileUsage::field_metadata()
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
            Cell::from(self.backend_start.to_string()),
            Cell::from(self.backend_age.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        clorinde::queries::stats::AutoVacuumStats::field_metadata()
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
        clorinde::queries::stats::CheckpointStatsPg17::field_metadata()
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
        clorinde::queries::stats::SchemaBySize::field_metadata()
    }
}

pub fn draw(f: &mut Frame<'_>, app: &mut App) {
    let cells = Layout::default()
        .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(f.area());
    let titles = app
        .tabs
        .titles
        .iter()
        .map(|t| Span::styled(*t, Style::default().fg(Color::Green)))
        .collect::<Vec<_>>();
    let mut tab_row = titles;
    // Add the [Q] Queries button to the tab bar
    tab_row.push(Span::styled(
        " [Q] Queries (case matters). [q] Quits",
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    ));
    let tabs = Tabs::new(tab_row)
        .block(Block::default().borders(Borders::ALL).title(app.title))
        .select(app.tabs.index);
    f.render_widget(tabs, cells[0]);
    match app.tabs.index {
        0..=3 => draw_first_tab(f, app, cells[1]),
        _ => {}
    };
    if app.query_modal_open {
        draw_query_modal(f, app);
    }

    // Draw search prompt/status on the bottom line
    {
        let area = f.area();
        if app.search_mode || !app.search_input.is_empty() {
            let y = area.y + area.height.saturating_sub(1);
            let status_area = Rect {
                x: area.x,
                y,
                width: area.width,
                height: 1,
            };
            let text = if app.search_mode {
                format!("/{}", app.search_input)
            } else {
                let total = app.search_results.len();
                let idx = if total > 0 { app.search_cursor + 1 } else { 0 };
                format!("Search: '{}' {}/{}", app.search_input, idx, total)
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
    }
}

fn draw_query_modal(f: &mut Frame<'_>, app: &mut App) {
    let area = centered_rect(40, 30, f.area());
    let queries = PredefinedQuery::all();
    let window_size = 10;
    let total = queries.len();
    let mut start = 0;
    let mut end = total.min(window_size);
    let sel = app.query_modal_index;
    if sel >= window_size / 2 && total > window_size {
        start = sel - window_size / 2;
        end = (start + window_size).min(total);
        if end - start < window_size {
            start = end.saturating_sub(window_size);
        }
    }
    let items: Vec<Line> = (start..end)
        .map(|i| {
            let q = &queries[i];
            if i == sel {
                Line::from(vec![Span::styled(
                    format!("> {:?}", q),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )])
            } else {
                Line::from(vec![Span::raw(format!("  {:?}", q))])
            }
        })
        .collect();
    let para = Paragraph::new(items)
        .block(Block::default().borders(Borders::ALL).title("Select Query"))
        .alignment(Alignment::Left);
    f.render_widget(para, area);
}

fn centered_rect(
    percent_x: u16,
    percent_y: u16,
    r: ratatui::layout::Rect,
) -> ratatui::layout::Rect {
    let popup_layout = ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([
            ratatui::layout::Constraint::Percentage((100 - percent_y) / 2),
            ratatui::layout::Constraint::Percentage(percent_y),
            ratatui::layout::Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    let vertical = popup_layout[1];
    let popup_layout = ratatui::layout::Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([
            ratatui::layout::Constraint::Percentage((100 - percent_x) / 2),
            ratatui::layout::Constraint::Percentage(percent_x),
            ratatui::layout::Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical);
    popup_layout[1]
}

fn draw_first_tab(f: &mut Frame<'_>, app: &mut App, area: Rect) {
    draw_text(f, app, area);
}

fn draw_text(f: &mut Frame<'_>, app: &mut App, area: Rect) {
    match app.selected_query {
        PredefinedQuery::LockInfo => {
            render_data_table(
                f,
                app,
                area,
                &app.lock_info_rows,
                TableConfig::new("Postgres Locks", "Loading lock info...")
                    .with_selection()
                    .with_column_widths(vec![16; 7]),
            );
        }
        PredefinedQuery::ConfigCheck => {
            let config = TableConfig::new("Config Check", "Loading config check...")
                .with_search()
                .with_selection()
                .with_column_widths(vec![18; 5]);
            if let Some(rows) = &app.config_check_rows {
                render_data_table(f, app, area, &Some(rows.clone()), config);
            } else {
                let msg = app
                    .config_check_error
                    .as_deref()
                    .unwrap_or(&config.loading_message);
                let para = Paragraph::new(msg)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(config.title.as_str()),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::ToastUsage => {
            render_data_table(
                f,
                app,
                area,
                &app.toast_stats_rows,
                TableConfig::new("TOAST Stats", "Loading TOAST stats...")
                    .with_column_widths(vec![16; 13]),
            );
        }
        PredefinedQuery::IndexBloat => {
            render_data_table(
                f,
                app,
                area,
                &app.index_bloat_rows,
                TableConfig::new("Index Bloat", "Loading index bloat...")
                    .with_column_widths(vec![24; 2]),
            );
        }
        PredefinedQuery::SlowQueries => {
            render_data_table(
                f,
                app,
                area,
                &app.slow_queries_rows,
                TableConfig::new("Slow Queries", "Loading slow queries...")
                    .with_column_widths(vec![16; 7]),
            );
        }
        PredefinedQuery::DatabaseSizes => {
            render_data_table(
                f,
                app,
                area,
                &app.database_sizes_rows,
                TableConfig::new("Database Sizes", "Loading database sizes...")
                    .with_column_widths(vec![20; 2]),
            );
        }
        PredefinedQuery::ActiveConnections => {
            let config = TableConfig::new("Active Connections", "Loading active connections...")
                .with_search()
                .with_selection()
                .with_column_widths(vec![16; 7]);
            if let Some(rows) = &app.active_connections_rows {
                render_data_table(f, app, area, &Some(rows.clone()), config);
            } else {
                let msg = if let Some(err) = &app.active_connections_error {
                    format!("Error: {}", err)
                } else {
                    config.loading_message.clone()
                };
                let para = Paragraph::new(msg)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(config.title.as_str()),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::HighIOTables => {
            render_data_table(
                f,
                app,
                area,
                &app.high_io_tables_rows,
                TableConfig::new("High IO Tables", "Loading high IO tables...")
                    .with_column_widths(vec![16; 6]),
            );
        }
        PredefinedQuery::IdleInTransaction => {
            render_data_table(
                f,
                app,
                area,
                &app.idle_in_transaction_rows,
                TableConfig::new("Idle in Transaction", "Loading idle in transaction...")
                    .with_column_widths(vec![16; 8]),
            );
        }
        PredefinedQuery::LongRunningTransactions => {
            render_data_table(
                f,
                app,
                area,
                &app.long_running_transactions_rows,
                TableConfig::new(
                    "Long Running Transactions",
                    "Loading long running transactions...",
                )
                .with_column_widths(vec![16; 6]),
            );
        }
        PredefinedQuery::TableBloat => {
            render_data_table(
                f,
                app,
                area,
                &app.table_bloat_rows,
                TableConfig::new("Table Bloat", "Loading table bloat...")
                    .with_column_widths(vec![16; 5]),
            );
        }
        PredefinedQuery::TempFileUsage => {
            render_data_table(
                f,
                app,
                area,
                &app.temp_file_usage_rows,
                TableConfig::new("Temp File Usage", "Loading temp file usage...")
                    .with_column_widths(vec![16; 6]),
            );
        }
        PredefinedQuery::AutovacuumStats => {
            render_data_table(
                f,
                app,
                area,
                &app.auto_vacuum_stats_rows,
                TableConfig::new("Autovacuum Stats", "Loading autovacuum stats...")
                    .with_selection()
                    .with_column_widths(vec![16; 12]),
            );
        }
        PredefinedQuery::CheckpointStats => {
            render_data_table(
                f,
                app,
                area,
                &app.checkpoint_stats_rows,
                TableConfig::new("Checkpoint Stats (pg17+)", "Loading checkpoint stats...")
                    .with_selection()
                    .with_column_widths(vec![18; 6]),
            );
        }
        PredefinedQuery::SchemaBySize => {
            render_data_table(
                f,
                app,
                area,
                &app.schema_by_size_rows,
                TableConfig::new("Schema Sizes", "Loading schema sizes...")
                    .with_selection()
                    .with_column_widths(vec![20, 15, 20]),
            );
        }
        _ => {
            let para = Paragraph::new("Not implemented yet. Select another query (press Q).")
                .block(Block::default().borders(Borders::ALL).title("Coming Soon"))
                .alignment(Alignment::Left);
            f.render_widget(para, area);
        }
    }
}
