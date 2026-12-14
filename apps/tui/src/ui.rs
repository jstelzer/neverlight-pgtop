use crate::app::{App, PanePosition};
use crate::query_system::PredefinedQuery;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
};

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
        " [q] Queries [?] Help [Q/Esc] Quit",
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
                render_pane_table(f, app, area, result, pane);
            }
        } else {
            // Render loading state
            let loading_msg = app
                .query_registry
                .get_info(query)
                .map(|info| info.loading_message)
                .unwrap_or("Loading...");

            let title = if app.focused_pane == pane {
                "🔍 Loading...".to_string()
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
        if app.get_selected_modal_query().is_some() {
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
                let selected_row = *app.selected_row.get(&PanePosition::Top).unwrap_or(&0);
                render_generic_table_single(f, area, result, selected_row);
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
            let name = q.name();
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
    area: Rect,
    result: &crate::query_system::QueryResult,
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

    render_rows_single(
        f,
        area,
        result,
        header,
        visible_rows,
        selected_row,
        &result.query_name,
    );
}

// Render table for a specific pane
fn render_pane_table(
    f: &mut Frame<'_>,
    app: &App,
    area: Rect,
    result: &crate::query_system::QueryResult,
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
    let view = PaneView {
        visible_rows,
        table_scroll,
        selected_row,
        is_focused,
    };
    render_rows(f, area, result, header, &view, &result.query_name);
}

/// Where a pane's table is scrolled to, and whether it has focus.
#[derive(Clone, Copy)]
struct PaneView {
    visible_rows: usize,
    table_scroll: usize,
    selected_row: usize,
    is_focused: bool,
}

fn render_rows(
    f: &mut Frame<'_>,
    area: Rect,
    result: &crate::query_system::QueryResult,
    header: Row,
    view: &PaneView,
    title: &str,
) {
    let PaneView {
        visible_rows,
        table_scroll,
        selected_row,
        is_focused,
    } = *view;
    {
        let rows = &result.rows;
        let start = table_scroll.min(rows.len().saturating_sub(visible_rows));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.iter().map(|cell| Cell::from(cell.as_str())));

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
        Line::from("  q           Open query selector modal"),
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
        Line::from("  Q/Esc       Quit pgtop"),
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
        let formatted_tps = if tps < 1.0 {
            format!(" | TPS: {:.3}", tps)
        } else if tps < 10.0 {
            format!(" | TPS: {:.2}", tps)
        } else {
            format!(" | TPS: {:.1}", tps)
        };
        spans.push(Span::styled(
            formatted_tps,
            Style::default().fg(Color::Yellow),
        ));
    }

    if let Some(qps) = conn.qps {
        let formatted_qps = if qps < 1.0 {
            format!(" | RPS: {:.3}", qps)
        } else if qps < 10.0 {
            format!(" | RPS: {:.2}", qps)
        } else {
            format!(" | RPS: {:.1}", qps)
        };
        spans.push(Span::styled(
            formatted_qps,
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

    // Database size instead of WAL rate for more useful info
    if let Some(db_size) = conn.db_size_mb {
        let formatted_size = if db_size < 1024.0 {
            format!(" | DB: {:.1} MB", db_size)
        } else {
            format!(" | DB: {:.1} GB", db_size / 1024.0)
        };
        spans.push(Span::styled(
            formatted_size,
            Style::default().fg(Color::Blue),
        ));
    }

    // Show total connections
    if let Some(total_conns) = conn.total_connections {
        let color = if total_conns > 80 {
            Color::Red
        } else if total_conns > 50 {
            Color::Yellow
        } else {
            Color::Green
        };
        spans.push(Span::styled(
            format!(" | Conn: {}", total_conns),
            Style::default().fg(color),
        ));
    }

    // Show replication lag for replicas
    if let Some(lag_seconds) = conn.replication_lag_seconds {
        let color = if lag_seconds > 300 {
            Color::Red
        } else if lag_seconds > 60 {
            Color::Yellow
        } else {
            Color::Green
        };
        let formatted_lag = if lag_seconds > 3600 {
            format!(" | Lag: {}h", lag_seconds / 3600)
        } else if lag_seconds > 60 {
            format!(" | Lag: {}m", lag_seconds / 60)
        } else {
            format!(" | Lag: {}s", lag_seconds)
        };
        spans.push(Span::styled(formatted_lag, Style::default().fg(color)));
    }

    // Add timing information and refresh countdown
    let stats_countdown = app
        .timing_config
        .stats_refresh_seconds
        .saturating_sub(app.tick_counter % app.timing_config.stats_refresh_seconds);
    let refresh_indicator = if stats_countdown <= 1 { "⟳" } else { "○" };
    spans.push(Span::styled(
        format!(
            " | Q:{}s S:{}s {}{}s",
            app.timing_config.query_refresh_seconds,
            app.timing_config.stats_refresh_seconds,
            refresh_indicator,
            stats_countdown
        ),
        Style::default().fg(Color::Gray),
    ));

    let status_line = Paragraph::new(Line::from(spans))
        .style(Style::default().bg(Color::DarkGray))
        .alignment(Alignment::Left);

    f.render_widget(status_line, area);
}

// Single-pane table for the Queries tab
fn render_rows_single(
    f: &mut Frame<'_>,
    area: Rect,
    result: &crate::query_system::QueryResult,
    header: Row,
    visible_rows: usize,
    selected_row: usize,
    title: &str,
) {
    {
        let rows = &result.rows;
        let start = selected_row
            .saturating_sub(visible_rows / 2)
            .min(rows.len().saturating_sub(visible_rows.min(rows.len())));
        let end = (start + visible_rows).min(rows.len());

        let data_rows = rows[start..end].iter().enumerate().map(|(i, row)| {
            let abs_index = start + i;
            let mut r = Row::new(row.iter().map(|cell| Cell::from(cell.as_str())));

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
