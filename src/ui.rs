use crate::app::App;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Tabs},
    Frame,
};

use crate::pgutils::PredefinedQuery;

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
    tab_row.push(Span::styled(" [Q] Queries ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
    let tabs = Tabs::new(tab_row)
        .block(Block::default().borders(Borders::ALL).title(app.title))
        .select(app.tabs.index);
    f.render_widget(tabs, cells[0]);
    match app.tabs.index {
        0 => draw_first_tab(f, app, cells[1]),
        _ => {}
    };
    if app.query_modal_open {
        draw_query_modal(f, app);
    }
}

fn draw_query_modal(f: &mut Frame<'_>, app: &mut App) {
    use ratatui::{
        layout::Alignment,
        style::{Style, Modifier, Color},
        widgets::{Block, Borders, Paragraph},
        text::Span,
    };
    let area = centered_rect(40, 30, f.area());
    let queries = vec![PredefinedQuery::LockInfo, PredefinedQuery::TableBloat];
    use ratatui::text::Line;
    let items: Vec<Line> = queries.iter().enumerate().map(|(i, q)| {
        if i == app.query_modal_index {
            Line::from(vec![Span::styled(
                format!("> {:?}", q),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            )])
        } else {
            Line::from(vec![Span::raw(format!("  {:?}", q))])
        }
    }).collect();
    let para = Paragraph::new(items)
        .block(Block::default().borders(Borders::ALL).title("Select Query"))
        .alignment(Alignment::Left);
    f.render_widget(para, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: ratatui::layout::Rect) -> ratatui::layout::Rect {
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
    use ratatui::widgets::{Table, Row, Cell};
    use ratatui::text::Span;

    match app.selected_query {
        PredefinedQuery::LockInfo => {
            let lock_info = app.pgclient.get_lock_info().expect("error unwrapping rows");
            let header_cells = [
                "pid", "username", "age", "mode", "locktype", "granted"
            ].iter().map(|h| Cell::from(Span::styled(*h, Style::default().add_modifier(Modifier::BOLD))));
            let header = Row::new(header_cells)
                .style(Style::default().fg(Color::Magenta))
                .bottom_margin(1);

            let rows: Vec<_> = lock_info.into_iter().map(|row| {
                Row::new(vec![
                    Cell::from(row.pid.to_string()),
                    Cell::from(row.usename),
                    Cell::from(row.age),
                    Cell::from(row.mode),
                    Cell::from(row.locktype),
                    Cell::from(row.granted.to_string()),
                ])
            }).collect();

            let table = Table::new(
                rows,
                [
                    Constraint::Length(8),      // pid
                    Constraint::Length(14),     // username
                    Constraint::Length(16),     // age
                    Constraint::Length(12),     // mode
                    Constraint::Length(14),     // locktype
                    Constraint::Length(8),      // granted
                ]
            )
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Postgres Locks",
                    Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));

            f.render_widget(table, area);
        },
        PredefinedQuery::TableBloat => {
            use ratatui::widgets::{Table, Row, Cell};
            use ratatui::text::Span;
            use ratatui::layout::Constraint;
            let rows = app.pgclient.run_predefined_query(PredefinedQuery::TableBloat).expect("error running bloat query");
            if rows.is_empty() {
                let para = ratatui::widgets::Paragraph::new("No table bloat data.")
                    .block(ratatui::widgets::Block::default().title("Table Bloat"));
                f.render_widget(para, area);
                return;
            }
            // Use column names from the first row
            let columns = rows[0].columns();
            let header_cells = columns.iter().map(|col| {
                Cell::from(Span::styled(col.name(), Style::default().add_modifier(Modifier::BOLD)))
            });
            let header = Row::new(header_cells)
                .style(Style::default().fg(Color::Cyan))
                .bottom_margin(1);
            let data_rows = rows.iter().map(|row| {
                let cells = columns.iter().enumerate().map(|(i, _)| {
                    // Try to get the value as a string, regardless of type
                    let val: String =
                        row.try_get::<usize, String>(i).ok()
                        .or_else(|| row.try_get::<usize, i64>(i).ok().map(|v| v.to_string()))
                        .or_else(|| row.try_get::<usize, f64>(i).ok().map(|v| v.to_string()))
                        .or_else(|| row.try_get::<usize, bool>(i).ok().map(|v| v.to_string()))

                        .unwrap_or_else(|| "".to_string());
                    Cell::from(val)
                });
                Row::new(cells)
            });
            let constraints = vec![Constraint::Length(16); columns.len()];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(ratatui::widgets::Block::default().title(Span::styled(
                    "Table Bloat",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        }
    }
}

