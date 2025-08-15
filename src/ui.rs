use crate::app::App;
use crate::query_system::PredefinedQuery;
use pgtop_queries::types::FieldMetadata;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame,
};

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
        pgtop_queries::queries::main::LockInfo::field_metadata()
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
            // Generic rendering using query's own metadata
            render_generic_table(f, app, area, result, app.selected_query);
        }
    } else {
        // Render loading state
        let loading_msg = app
            .query_registry
            .get_info(app.selected_query)
            .map(|info| info.loading_message)
            .unwrap_or("Loading...");

        let para = Paragraph::new(loading_msg)
            .block(Block::default().borders(Borders::ALL).title("Loading"))
            .alignment(Alignment::Left);
        f.render_widget(para, area);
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

    let title = format!(
        "Select Query ({}/{}) - showing {}-{}",
        sel + 1,
        total,
        start,
        end.saturating_sub(1)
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

fn render_generic_table(
    f: &mut Frame<'_>,
    app: &App,
    area: Rect,
    result: &crate::query_system::QueryResult,
    query_type: crate::query_system::PredefinedQuery,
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
            render_typed_rows::<crate::pgutils::LockInfo>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Lock Info",
            );
        }
        crate::query_system::PredefinedQuery::SchemaBySize => {
            render_typed_rows::<crate::pgutils::SchemaBySize>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Schema Sizes",
            );
        }
        crate::query_system::PredefinedQuery::ActiveConnections => {
            render_typed_rows::<crate::pgutils::ActiveConnections>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Active Connections",
            );
        }
        crate::query_system::PredefinedQuery::DatabaseSizes => {
            render_typed_rows::<crate::pgutils::DatabaseSizes>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Database Sizes",
            );
        }
        crate::query_system::PredefinedQuery::TableBloat => {
            render_typed_rows::<crate::pgutils::TableBloat>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Table Bloat",
            );
        }
        crate::query_system::PredefinedQuery::LongRunningTransactions => {
            render_typed_rows::<crate::pgutils::LongRunningTransactions>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Long Running Transactions",
            );
        }
        crate::query_system::PredefinedQuery::IdleInTransaction => {
            render_typed_rows::<crate::pgutils::IdleInTransaction>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Idle in Transaction",
            );
        }
        crate::query_system::PredefinedQuery::SlowQueries => {
            render_typed_rows::<crate::pgutils::SlowQueries>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Slow Queries",
            );
        }
        crate::query_system::PredefinedQuery::HighIOTables => {
            render_typed_rows::<crate::pgutils::HighIoTables>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "High IO Tables",
            );
        }
        crate::query_system::PredefinedQuery::TempFileUsage => {
            render_typed_rows::<crate::pgutils::TempFileUsage>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Temp File Usage",
            );
        }
        crate::query_system::PredefinedQuery::AutovacuumStats => {
            render_typed_rows::<crate::pgutils::AutoVacuumStats>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Autovacuum Stats",
            );
        }
        crate::query_system::PredefinedQuery::ConfigCheck => {
            render_typed_rows::<crate::pgutils::ConfigCheck>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Config Check",
            );
        }
        crate::query_system::PredefinedQuery::BgWriterStats => {
            render_typed_rows::<crate::pgutils::CheckpointStatsPg17>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "BG Writer Stats",
            );
        }
        crate::query_system::PredefinedQuery::CheckpointStats => {
            render_typed_rows::<crate::pgutils::CheckpointStatsPg17>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Checkpoint Stats",
            );
        }
        crate::query_system::PredefinedQuery::IndexBloat => {
            render_typed_rows::<crate::pgutils::IndexBloat>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Index Bloat",
            );
        }
        crate::query_system::PredefinedQuery::ToastUsage => {
            render_typed_rows::<crate::pgutils::ToastStats>(
                f,
                app,
                area,
                result,
                header,
                visible_rows,
                "Toast Usage",
            );
        }
    }
}

fn render_typed_rows<T: TableRenderable + Clone + 'static>(
    f: &mut Frame<'_>,
    app: &App,
    area: Rect,
    result: &crate::query_system::QueryResult,
    header: Row,
    visible_rows: usize,
    title: &str,
) {
    if let Some(rows) = result.get_rows::<T>() {
        let start = app
            .table_scroll
            .min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.to_cells());

            if app.selected_row == abs_index {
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
                Block::default().title(Span::styled(
                    title,
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                )),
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
