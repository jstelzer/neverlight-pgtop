mod help;
mod table;
mod top_bar;

use help::draw_help_modal;
use table::{render_generic_table_single, render_pane_table};
use top_bar::render_top_bar;

use crate::app::App;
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
        .map(|t| Span::styled(t.as_str(), Style::default().fg(Color::Green)))
        .collect::<Vec<_>>();

    let mut tab_row = titles;
    tab_row.push(Span::styled(
        crate::mouse::TAB_BAR_HINTS,
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    ));

    let tabs = Tabs::new(tab_row)
        .block(Block::default().borders(Borders::ALL).title(app.title))
        .select(app.tabs.index);
    f.render_widget(tabs, main_chunks[1]);
    app.tab_bar = crate::mouse::tab_bar_targets(main_chunks[1], &app.tabs.titles);

    app.pane_area = main_chunks[2];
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
    crate::layout_mode::draw(f, app);
}

fn render_current_query(f: &mut Frame<'_>, app: &App, area: Rect) {
    let Some(tab) = app.current_tab() else {
        render_single_query_view(f, app, area);
        return;
    };
    for (pane, pane_area) in tab.areas(area).into_iter().enumerate() {
        render_pane(f, app, pane_area, pane);
    }
}

/// The line over a pane whose rows hide other sessions from this role
/// (#67), and the area left under it.
fn sessions_notice(f: &mut Frame<'_>, app: &App, area: Rect, query: PredefinedQuery) -> Rect {
    let Some(notice) = app.connection_info.sessions_notice(query) else {
        return area;
    };
    let [line, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    f.render_widget(
        Paragraph::new(notice).style(Style::default().fg(Color::Black).bg(Color::Yellow)),
        line,
    );
    rest
}

// Render a single pane with focus highlighting
fn render_pane(f: &mut Frame<'_>, app: &App, area: Rect, pane: usize) {
    if let Some(query) = app.get_query_for_pane(pane) {
        let area = sessions_notice(f, app, area, query);
        if let Some(result) = app.get_pane_result(pane) {
            if let Some(error) = &result.error {
                // Render error
                let title = if app.focused_pane == pane {
                    format!("🔍 {} (ERROR)", result.title())
                } else {
                    format!("{} (ERROR)", result.title())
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
        if let Some(query) = app.get_selected_modal_query() {
            let area = sessions_notice(f, app, area, query);
            if let Some(error) = &result.error {
                // Render error
                let para = Paragraph::new(format!("Error: {}", error))
                    .block(Block::default().borders(Borders::ALL).title(result.title()))
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            } else {
                let selected_row = *app.selected_row.get(&0).unwrap_or(&0);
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
