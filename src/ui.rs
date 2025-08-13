use crate::app::App;
use crate::query_system::PredefinedQuery;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame,
};
use clorinde::types::FieldMetadata;

// Trait for types that can be rendered as table rows
pub trait TableRenderable: std::fmt::Debug {
    fn to_cells(&self) -> Vec<Cell<'_>>;
    fn field_metadata() -> &'static [FieldMetadata];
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
        clorinde::queries::main::LockInfo::field_metadata()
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
            Cell::from(self.backend_start.to_rfc3339()),
            Cell::from(self.backend_age.to_string()),
        ]
    }

    fn field_metadata() -> &'static [FieldMetadata] {
        clorinde::queries::stats::AutoVacuumStats::field_metadata()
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
        clorinde::queries::stats::ConfigCheck::field_metadata()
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
        clorinde::queries::stats::ToastStats::field_metadata()
    }
}

// Much simpler rendering - no massive match statements!
pub fn draw(f: &mut Frame<'_>, app: &mut App) {
    let cells = Layout::default()
        .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(f.area());
        
    // Render tabs
    let titles = app
        .tabs
        .titles
        .iter()
        .map(|t| Span::styled(*t, Style::default().fg(Color::Green)))
        .collect::<Vec<_>>();
        
    let mut tab_row = titles;
    tab_row.push(Span::styled(
        " [Q] Queries [q] Quit",
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    ));
    
    let tabs = Tabs::new(tab_row)
        .block(Block::default().borders(Borders::ALL).title(app.title))
        .select(app.tabs.index);
    f.render_widget(tabs, cells[0]);
    
    // Render current query data
    render_current_query(f, app, cells[1]);
    
    // Render modal if open
    if app.query_modal_open {
        draw_query_modal(f, app);
    }
    
    // Render search status
    if app.search_state.mode || app.search_state.is_active() {
        draw_search_status(f, app);
    }
}

fn render_current_query(f: &mut Frame<'_>, app: &App, area: Rect) {
    if let Some(result) = app.get_current_result() {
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
        } else {
            // Render data based on query type - this is where we'd dispatch
            match app.selected_query {
                PredefinedQuery::LockInfo => {
                    render_lock_info_table(f, app, area, result);
                }
                PredefinedQuery::SchemaBySize => {
                    render_schema_by_size_table(f, app, area, result);
                }
                PredefinedQuery::ActiveConnections => {
                    render_active_connections_table(f, app, area, result);
                }
                PredefinedQuery::DatabaseSizes => {
                    render_database_sizes_table(f, app, area, result);
                }
                PredefinedQuery::TableBloat => {
                    render_table_bloat_table(f, app, area, result);
                }
                PredefinedQuery::LongRunningTransactions => {
                    render_long_running_transactions_table(f, app, area, result);
                }
                PredefinedQuery::IdleInTransaction => {
                    render_idle_in_transaction_table(f, app, area, result);
                }
                PredefinedQuery::SlowQueries => {
                    render_slow_queries_table(f, app, area, result);
                }
                PredefinedQuery::HighIOTables => {
                    render_high_io_tables_table(f, app, area, result);
                }
                PredefinedQuery::TempFileUsage => {
                    render_temp_file_usage_table(f, app, area, result);
                }
                PredefinedQuery::AutovacuumStats => {
                    render_autovacuum_stats_table(f, app, area, result);
                }
                PredefinedQuery::ConfigCheck => {
                    render_config_check_table(f, app, area, result);
                }
                PredefinedQuery::BgWriterStats => {
                    render_bg_writer_stats_table(f, app, area, result);
                }
                PredefinedQuery::CheckpointStats => {
                    render_checkpoint_stats_table(f, app, area, result);
                }
                PredefinedQuery::IndexBloat => {
                    render_index_bloat_table(f, app, area, result);
                }
                PredefinedQuery::ToastUsage => {
                    render_toast_usage_table(f, app, area, result);
                }
            }
        }
    } else {
        // Render loading state
        let loading_msg = app.query_registry
            .get_info(app.selected_query)
            .map(|info| info.loading_message)
            .unwrap_or("Loading...");
            
        let para = Paragraph::new(loading_msg)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Loading"),
            )
            .alignment(Alignment::Left);
        f.render_widget(para, area);
    }
}

fn render_lock_info_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::LockInfo;
    
    if let Some(rows) = result.get_rows::<LockInfo>() {
        // Generate header
        let header = Row::new(vec![
            Cell::from("PID"),
            Cell::from("Age"),
            Cell::from("User"),
            Cell::from("Query"),
            Cell::from("Mode"),
            Cell::from("Lock Type"),
            Cell::from("Granted"),
        ]);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        // Generate data rows
        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(16); 7])
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    "Lock Info",
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_schema_by_size_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::SchemaBySize;
    
    if let Some(rows) = result.get_rows::<SchemaBySize>() {
        // Generate header
        let header = Row::new(vec![
            Cell::from("Schema Name"),
            Cell::from("Total Size"),
            Cell::from("Size Bytes"),
        ]);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        // Generate data rows
        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(20), Constraint::Length(15), Constraint::Length(20)])
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    "Schema Sizes",
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_active_connections_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::ActiveConnections;
    
    if let Some(rows) = result.get_rows::<ActiveConnections>() {
        // Generate header
        let header = Row::new(vec![
            Cell::from("Database"),
            Cell::from("User"),
            Cell::from("Client IP"),
            Cell::from("Application"),
            Cell::from("State"),
            Cell::from("Query Start"),
            Cell::from("Query"),
        ]);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        // Generate data rows
        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(16); 7])
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    "Active Connections",
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_database_sizes_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::DatabaseSizes;
    
    if let Some(rows) = result.get_rows::<DatabaseSizes>() {
        // Generate header
        let header = Row::new(vec![
            Cell::from("Database Name"),
            Cell::from("Size (bytes)"),
        ]);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        // Generate data rows
        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(20), Constraint::Length(15)])
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    "Database Sizes",
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn draw_query_modal(f: &mut Frame<'_>, app: &mut App) {
    let area = centered_rect(60, 60, f.area());
    let queries = PredefinedQuery::all();
    let window_size = 14;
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
        
    let title = format!("Select Query ({}/{}) - showing {}-{}", sel + 1, total, start, end.saturating_sub(1));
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
        let idx = if total > 0 { app.search_state.cursor + 1 } else { 0 };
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

fn render_table_bloat_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::TableBloat;
    
    if let Some(rows) = result.get_rows::<TableBloat>() {
        // Generate header
        let header = Row::new(vec![
            Cell::from("Schema"),
            Cell::from("Table"),
            Cell::from("Live Bytes"),
            Cell::from("Dead Bytes"),
            Cell::from("Bloat Ratio"),
        ]);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        // Generate data rows
        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(15), Constraint::Length(20), Constraint::Length(15), Constraint::Length(15), Constraint::Length(12)])
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    "Table Bloat",
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(1);

        f.render_widget(table, area);
    }
}

fn render_long_running_transactions_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::LongRunningTransactions;
    
    if let Some(rows) = result.get_rows::<LongRunningTransactions>() {
        // Generate header
        let header = Row::new(vec![
            Cell::from("Database"),
            Cell::from("PID"),
            Cell::from("User"),
            Cell::from("State"),
            Cell::from("Backend XMin"),
            Cell::from("Transaction Start"),
        ]);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        // Generate data rows
        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(12), Constraint::Length(8), Constraint::Length(12), Constraint::Length(10), Constraint::Length(12), Constraint::Length(20)])
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    "Long Running Transactions",
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_idle_in_transaction_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::IdleInTransaction;
    
    if let Some(rows) = result.get_rows::<IdleInTransaction>() {
        // Generate header
        let header = Row::new(vec![
            Cell::from("Database"),
            Cell::from("PID"),
            Cell::from("User"),
            Cell::from("Application"),
            Cell::from("Client IP"),
            Cell::from("State"),
            Cell::from("Transaction Start"),
            Cell::from("Query"),
        ]);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        // Generate data rows
        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(12), Constraint::Length(8), Constraint::Length(12), Constraint::Length(15), Constraint::Length(15), Constraint::Length(10), Constraint::Length(20), Constraint::Min(30)])
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    "Idle in Transaction",
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_slow_queries_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::SlowQueries;
    
    if let Some(rows) = result.get_rows::<SlowQueries>() {
        // Generate header
        let header = Row::new(vec![
            Cell::from("PID"),
            Cell::from("User"),
            Cell::from("Database"),
            Cell::from("State"),
            Cell::from("Query Start"),
            Cell::from("Duration"),
            Cell::from("Query"),
        ]);

        // Handle pagination
        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        // Generate data rows
        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(8), Constraint::Length(12), Constraint::Length(12), Constraint::Length(10), Constraint::Length(20), Constraint::Length(15), Constraint::Min(30)])
            .header(header)
            .block(
                Block::default().title(Span::styled(
                    "Slow Queries",
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_high_io_tables_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::HighIoTables;
    
    if let Some(rows) = result.get_rows::<HighIoTables>() {
        let header = Row::new(vec![
            Cell::from("Table"),
            Cell::from("Seq Scan"),
            Cell::from("Idx Scan"),
            Cell::from("N Tup Ins"),
            Cell::from("N Tup Upd"),
            Cell::from("N Tup Del"),
        ]);

        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(20), Constraint::Length(12), Constraint::Length(12), Constraint::Length(12), Constraint::Length(12), Constraint::Length(12)])
            .header(header)
            .block(Block::default().title(Span::styled("High IO Tables", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))))
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_temp_file_usage_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::TempFileUsage;
    
    if let Some(rows) = result.get_rows::<TempFileUsage>() {
        let header = Row::new(vec![
            Cell::from("Database"),
            Cell::from("PID"),
            Cell::from("User"),
            Cell::from("Query"),
            Cell::from("Temp Files"),
            Cell::from("Temp Bytes"),
        ]);

        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(15), Constraint::Length(8), Constraint::Length(12), Constraint::Min(30), Constraint::Length(12), Constraint::Length(15)])
            .header(header)
            .block(Block::default().title(Span::styled("Temp File Usage", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))))
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_autovacuum_stats_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::AutoVacuumStats;
    
    if let Some(rows) = result.get_rows::<AutoVacuumStats>() {
        let header = Row::new(vec![
            Cell::from("Database"),
            Cell::from("Schema"),
            Cell::from("Table"),
            Cell::from("PID"),
            Cell::from("Phase"),
            Cell::from("Total"),
            Cell::from("Scanned"),
            Cell::from("Vacuumed"),
            Cell::from("Idx Vac"),
            Cell::from("Dead IDs"),
            Cell::from("Start"),
            Cell::from("Age"),
        ]);

        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(10); 12])
            .header(header)
            .block(Block::default().title(Span::styled("Autovacuum Stats", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))))
            .column_spacing(1);

        f.render_widget(table, area);
    }
}

fn render_config_check_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::ConfigCheck;
    
    if let Some(rows) = result.get_rows::<ConfigCheck>() {
        let header = Row::new(vec![
            Cell::from("Name"),
            Cell::from("Value"),
            Cell::from("Unit"),
            Cell::from("Source"),
            Cell::from("Restart"),
            Cell::from("Section"),
            Cell::from("Note"),
            Cell::from("Severity"),
        ]);

        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(25), Constraint::Length(15), Constraint::Length(8), Constraint::Length(12), Constraint::Length(8), Constraint::Length(12), Constraint::Min(20), Constraint::Length(10)])
            .header(header)
            .block(Block::default().title(Span::styled("Config Check", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))))
            .column_spacing(1);

        f.render_widget(table, area);
    }
}

fn render_bg_writer_stats_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::CheckpointStatsPg17; // BgWriterStats uses the same data as CheckpointStats
    
    if let Some(rows) = result.get_rows::<CheckpointStatsPg17>() {
        let header = Row::new(vec![
            Cell::from("Timed Checkpoints"),
            Cell::from("Requested Checkpoints"),
            Cell::from("Write Time (ms)"),
            Cell::from("Sync Time (ms)"),
            Cell::from("Buffers Written"),
            Cell::from("Stats Reset"),
        ]);

        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(18), Constraint::Length(20), Constraint::Length(15), Constraint::Length(15), Constraint::Length(16), Constraint::Length(15)])
            .header(header)
            .block(Block::default().title(Span::styled("BG Writer Stats", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))))
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_checkpoint_stats_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::CheckpointStatsPg17;
    
    if let Some(rows) = result.get_rows::<CheckpointStatsPg17>() {
        let header = Row::new(vec![
            Cell::from("Timed"),
            Cell::from("Requested"),
            Cell::from("Write Time (ms)"),
            Cell::from("Sync Time (ms)"),
            Cell::from("Buffers"),
            Cell::from("Stats Reset"),
        ]);

        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(12), Constraint::Length(12), Constraint::Length(15), Constraint::Length(15), Constraint::Length(12), Constraint::Length(15)])
            .header(header)
            .block(Block::default().title(Span::styled("Checkpoint Stats", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))))
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_index_bloat_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::IndexBloat;
    
    if let Some(rows) = result.get_rows::<IndexBloat>() {
        let header = Row::new(vec![
            Cell::from("Index Name"),
            Cell::from("Size (bytes)"),
        ]);

        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Min(30), Constraint::Length(15)])
            .header(header)
            .block(Block::default().title(Span::styled("Index Bloat", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))))
            .column_spacing(2);

        f.render_widget(table, area);
    }
}

fn render_toast_usage_table(f: &mut Frame<'_>, app: &App, area: Rect, result: &crate::query_system::QueryResult) {
    use crate::pgutils::ToastStats;
    
    if let Some(rows) = result.get_rows::<ToastStats>() {
        let header = Row::new(vec![
            Cell::from("Schema"),
            Cell::from("Table"),
            Cell::from("Toast Schema"),
            Cell::from("Toast Table"),
            Cell::from("Total Bytes"),
            Cell::from("Table Bytes"),
            Cell::from("Index Bytes"),
            Cell::from("Live Tuples"),
            Cell::from("Dead Tuples"),
            Cell::from("Last AutoVac"),
            Cell::from("Last Vacuum"),
            Cell::from("Last Analyze"),
            Cell::from("Last AutoAnalyze"),
        ]);

        let header_and_borders = 3;
        let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
        let start = app.table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());
            if app.selected_row == abs_index {
                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
            }
            r
        });

        let table = Table::new(data_rows, vec![Constraint::Length(10); 13])
            .header(header)
            .block(Block::default().title(Span::styled("Toast Usage", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))))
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