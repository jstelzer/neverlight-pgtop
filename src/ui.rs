use crate::app::App;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame,
};

use crate::app::PredefinedQuery;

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
        0 | 1 | 2 | 3 => draw_first_tab(f, app, cells[1]),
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
    // Determine current matched row index (absolute within dataset), if any
    let current_match = app.search_results.get(app.search_cursor).copied();
    // Currently selected row (absolute index within dataset)
    let selected_abs = Some(app.selected_row);
    match app.selected_query {
        PredefinedQuery::LockInfo => {
            // TODO: These headers should come from the metadata in the query being executed.
            // We can get at them via the  field_metadata on the query. It will return a list of
            // FieldMetadata objects, which have a name field. and a type field. For the headers, we only need the name.

            if let Some(rows) = &app.lock_info_rows {
                // Dynamically generate headers from field metadata
                let header = Row::new(
                    clorinde::queries::main::LockInfo::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let _end = (start + visible_rows).min(rows.len());
                let data_rows =
                    rows.iter()
                        .enumerate()
                        .skip(start)
                        .take(visible_rows)
                        .map(|(i, row)| {
                            let mut r = Row::new(vec![
                                Cell::from(row.pid.to_string()),
                                Cell::from(row.age.as_str()),
                                Cell::from(row.usename.as_str()),
                                Cell::from(row.query.as_str()),
                                Cell::from(row.mode.as_str()),
                                Cell::from(row.locktype.as_str()),
                                Cell::from(row.granted.to_string()),
                            ]);
                            if selected_abs == Some(i) {
                                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
                            } else if current_match == Some(i) {
                                r = r.style(Style::default().fg(Color::Black).bg(Color::Yellow));
                            }
                            r
                        });
                let constraints = vec![Constraint::Length(16); 7];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Postgres Locks",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading lock info...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Postgres Locks"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::ConfigCheck => {
            if let Some(rows) = &app.config_check_rows {
                let header = Row::new(
                    clorinde::queries::stats::ConfigCheck::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Build index list according to search filtering
                let mut indices: Vec<usize> = if app.search_input.is_empty() {
                    (0..rows.len()).collect()
                } else {
                    app.search_results.clone()
                };
                // Determine visible window over filtered set
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = indices.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(indices.len());
                indices.truncate(end);
                let data_rows = indices[start..end].iter().map(|&i| {
                    let row = &rows[i];
                    let mut r = Row::new(vec![
                        Cell::from(row.name.as_str()),
                        Cell::from(row.current_value.as_str()),
                        Cell::from(row.unit.as_str()),
                        Cell::from(row.source.as_str()),
                        Cell::from(row.pending_restart.to_string()),
                        Cell::from(row.section.as_str()),
                        Cell::from(row.note.as_str()),
                        Cell::from(row.severity.as_str()),
                    ]);
                    if selected_abs == Some(i) {
                        r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
                    } else if current_match == Some(i) {
                        r = r.style(Style::default().fg(Color::Black).bg(Color::Yellow));
                    }
                    r
                });
                let constraints = vec![Constraint::Length(18); 8];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Config Check",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else if let Some(err) = &app.config_check_error {
                let para = Paragraph::new(err.as_str())
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Config Check (error)"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            } else {
                let para = Paragraph::new("Loading config check...")
                    .block(Block::default().borders(Borders::ALL).title("Config Check"))
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::ToastUsage => {
            if let Some(rows) = &app.toast_stats_rows {
                let header = Row::new(
                    clorinde::queries::stats::ToastStats::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.schema_name.as_str()),
                        Cell::from(row.table_name.as_str()),
                        Cell::from(row.toast_schema.as_str()),
                        Cell::from(row.toast_table_name.as_str()),
                        Cell::from(row.toast_total_bytes.to_string()),
                        Cell::from(row.toast_table_bytes.to_string()),
                        Cell::from(row.toast_index_bytes.to_string()),
                        Cell::from(row.toast_live_tuples.to_string()),
                        Cell::from(row.toast_dead_tuples.to_string()),
                        Cell::from(row.last_autovacuum.to_string()),
                        Cell::from(row.last_vacuum.to_string()),
                        Cell::from(row.last_analyze.to_string()),
                        Cell::from(row.last_autoanalyze.to_string()),
                    ])
                });
                let constraints = vec![Constraint::Length(18); 13];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "TOAST Stats",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading TOAST stats...")
                    .block(Block::default().borders(Borders::ALL).title("TOAST Stats"))
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::IndexBloat => {
            if let Some(rows) = &app.index_bloat_rows {
                let header = Row::new(
                    clorinde::queries::stats::IndexBloat::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.index_name.as_str()),
                        Cell::from(row.index_size_bytes.to_string()),
                    ])
                });
                let constraints = vec![Constraint::Length(24); 2];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Index Bloat",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading index bloat...")
                    .block(Block::default().borders(Borders::ALL).title("Index Bloat"))
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::SlowQueries => {
            if let Some(rows) = &app.slow_queries_rows {
                let header = Row::new(
                    clorinde::queries::activity::SlowQueries::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.pid.to_string()),
                        Cell::from(row.usename.as_str()),
                        Cell::from(row.datname.as_str()),
                        Cell::from(row.state.as_str()),
                        Cell::from(row.query_start.as_str()),
                        Cell::from(row.duration.as_str()),
                        Cell::from(row.query.as_str()),
                    ])
                });
                let constraints = vec![Constraint::Length(16); 7];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Slow Queries",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading slow queries...")
                    .block(Block::default().borders(Borders::ALL).title("Slow Queries"))
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::DatabaseSizes => {
            if let Some(rows) = &app.database_sizes_rows {
                let header = Row::new(
                    clorinde::queries::stats::DatabaseSizes::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.datname.as_str()),
                        Cell::from(row.size_bytes.to_string()),
                    ])
                });
                let constraints = vec![Constraint::Length(20); 2];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Database Sizes",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading database sizes...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Database Sizes"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::ActiveConnections => {
            if let Some(rows) = &app.active_connections_rows {
                let header = Row::new(
                    clorinde::queries::activity::ActiveConnections::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Build index list according to search filtering
                let mut indices: Vec<usize> = if app.search_input.is_empty() {
                    (0..rows.len()).collect()
                } else {
                    app.search_results.clone()
                };
                // Determine visible window over filtered set
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = indices.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(indices.len());
                indices.truncate(end);
                let data_rows = indices[start..end].iter().map(|&i| {
                    let row = &rows[i];
                    let mut r = Row::new(vec![
                        Cell::from(row.datname.as_str()),
                        Cell::from(row.usename.as_str()),
                        Cell::from(row.client_addr.to_string()),
                        Cell::from(row.application_name.as_str()),
                        Cell::from(row.state.as_str()),
                        Cell::from(row.query_start.to_string()),
                        Cell::from(row.query.as_str()),
                    ]);
                    if selected_abs == Some(i) {
                        r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
                    } else if current_match == Some(i) {
                        r = r.style(Style::default().fg(Color::Black).bg(Color::Yellow));
                    }
                    r
                });
                let constraints = vec![Constraint::Length(16); 7];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Active Connections",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else if let Some(err) = &app.active_connections_error {
                let para = Paragraph::new(format!("Error: {}", err))
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Active Connections (error)"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            } else {
                let para = Paragraph::new("Loading active connections...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Active Connections"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::HighIOTables => {
            if let Some(rows) = &app.high_io_tables_rows {
                let header = Row::new(
                    clorinde::queries::activity::HighIoTables::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.table.as_str()),
                        Cell::from(row.seq_scan.to_string()),
                        Cell::from(row.idx_scan.to_string()),
                        Cell::from(row.n_tup_ins.to_string()),
                        Cell::from(row.n_tup_upd.to_string()),
                        Cell::from(row.n_tup_del.to_string()),
                    ])
                });
                let constraints = vec![Constraint::Length(16); 6];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "High IO Tables",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading high IO tables...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("High IO Tables"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::IdleInTransaction => {
            if let Some(rows) = &app.idle_in_transaction_rows {
                let header = Row::new(
                    clorinde::queries::activity::IdleInTransaction::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.datname.as_str()),
                        Cell::from(row.pid.to_string()),
                        Cell::from(row.usename.as_str()),
                        Cell::from(row.application_name.as_str()),
                        Cell::from(row.client_addr.as_str()),
                        Cell::from(row.state.as_str()),
                        Cell::from(row.xact_start.as_str()),
                        Cell::from(row.query.as_str()),
                    ])
                });
                let constraints = vec![Constraint::Length(16); 8];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Idle in Transaction",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading idle in transaction...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Idle in Transaction"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::LongRunningTransactions => {
            if let Some(rows) = &app.long_running_transactions_rows {
                let header = Row::new(
                    clorinde::queries::activity::LongRunningTransactions::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.datname.as_str()),
                        Cell::from(row.pid.to_string()),
                        Cell::from(row.usename.as_str()),
                        Cell::from(row.state.as_str()),
                        Cell::from(row.backend_xmin.as_str()),
                        Cell::from(row.xact_start.as_str()),
                    ])
                });
                let constraints = vec![Constraint::Length(16); 6];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Long Running Transactions",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading long running transactions...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Long Running Transactions"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::TableBloat => {
            if let Some(rows) = &app.table_bloat_rows {
                let header = Row::new(
                    clorinde::queries::stats::TableBloat::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.schema.as_str()),
                        Cell::from(row.table.as_str()),
                        Cell::from(row.live_bytes.to_string()),
                        Cell::from(row.dead_bytes.to_string()),
                        Cell::from(row.bloat_ratio.to_string()),
                    ])
                });
                let constraints = vec![Constraint::Length(16); 5];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Table Bloat",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading table bloat...")
                    .block(Block::default().borders(Borders::ALL).title("Table Bloat"))
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::TempFileUsage => {
            if let Some(rows) = &app.temp_file_usage_rows {
                let header = Row::new(
                    clorinde::queries::activity::TempFileUsage::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let end = (start + visible_rows).min(rows.len());
                let data_rows = rows[start..end].iter().map(|row| {
                    Row::new(vec![
                        Cell::from(row.datname.as_str()),
                        Cell::from(row.pid.to_string()),
                        Cell::from(row.usename.as_str()),
                        Cell::from(row.query.as_str()),
                        Cell::from(row.temp_files.to_string()),
                        Cell::from(row.temp_bytes.to_string()),
                    ])
                });
                let constraints = vec![Constraint::Length(16); 6];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Temp File Usage",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading temp file usage...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Temp File Usage"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::AutovacuumStats => {
            if let Some(rows) = &app.auto_vacuum_stats_rows {
                let header = Row::new(
                    clorinde::queries::stats::AutoVacuumStats::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                // Determine visible window and clamp scroll
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let _end = (start + visible_rows).min(rows.len());
                let data_rows =
                    rows.iter()
                        .enumerate()
                        .skip(start)
                        .take(visible_rows)
                        .map(|(i, row)| {
                            let mut r = Row::new(vec![
                                Cell::from(row.database_name.as_str()),
                                Cell::from(row.schema_name.as_str()),
                                Cell::from(row.table_name.as_str()),
                                Cell::from(row.pid.to_string()),
                                Cell::from(row.phase.as_str()),
                                Cell::from(row.heap_blks_total.to_string()),
                                Cell::from(row.heap_blks_scanned.to_string()),
                                Cell::from(row.heap_blks_vacuumed.to_string()),
                                Cell::from(row.index_vacuum_count.to_string()),
                                Cell::from(row.dead_item_ids.to_string()),
                                Cell::from(row.backend_start.to_string()),
                                Cell::from(row.backend_age.to_string()),
                            ]);
                            if selected_abs == Some(i) {
                                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
                            } else if current_match == Some(i) {
                                r = r.style(Style::default().fg(Color::Black).bg(Color::Yellow));
                            }
                            r
                        });
                let constraints = vec![Constraint::Length(16); 12];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Autovacuum Stats",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading autovacuum stats...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Autovacuum Stats"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        PredefinedQuery::CheckpointStats => {
            if let Some(rows) = &app.checkpoint_stats_rows {
                let header = Row::new(
                    clorinde::queries::stats::CheckpointStatsPg17::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>(),
                );
                let header_and_borders = 3; // 1 header row + 2 borders
                let visible_rows = area.height.saturating_sub(header_and_borders).max(1) as usize;
                let max_start = rows.len().saturating_sub(visible_rows);
                let start = app.table_scroll.min(max_start);
                let data_rows =
                    rows.iter()
                        .enumerate()
                        .skip(start)
                        .take(visible_rows)
                        .map(|(i, row)| {
                            let mut r = Row::new(vec![
                                Cell::from(row.checkpoints_timed.to_string()),
                                Cell::from(row.checkpoints_requested.to_string()),
                                Cell::from(row.checkpoint_write_time_ms.to_string()),
                                Cell::from(row.checkpoint_sync_time_ms.to_string()),
                                Cell::from(row.buffers_checkpoint.to_string()),
                                Cell::from(row.stats_reset_epoch.to_string()),
                            ]);
                            if selected_abs == Some(i) {
                                r = r.style(Style::default().fg(Color::Black).bg(Color::Cyan));
                            } else if current_match == Some(i) {
                                r = r.style(Style::default().fg(Color::Black).bg(Color::Yellow));
                            }
                            r
                        });
                let constraints = vec![Constraint::Length(18); 6];

                let table = Table::new(data_rows, constraints)
                    .header(header)
                    .block(
                        Block::default().title(Span::styled(
                            "Checkpoint Stats (pg17+)",
                            Style::default()
                                .fg(Color::Magenta)
                                .add_modifier(Modifier::BOLD),
                        )),
                    )
                    .column_spacing(2)
                    .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

                f.render_widget(table, area);
            } else {
                let para = Paragraph::new("Loading checkpoint stats...")
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Checkpoint Stats (pg17+)"),
                    )
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        }
        _ => {
            let para = Paragraph::new("Not implemented yet. Select another query (press Q).")
                .block(Block::default().borders(Borders::ALL).title("Coming Soon"))
                .alignment(Alignment::Left);
            f.render_widget(para, area);
        }
    }
}
