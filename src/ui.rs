use crate::app::App;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, Borders, Tabs},
    Frame,
};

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
    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title(app.title))
        .select(app.tabs.index);
    f.render_widget(tabs, cells[0]);
    match app.tabs.index {
        0 => draw_first_tab(f, app, cells[1]),
        _ => {}
    };
}

fn draw_first_tab(f: &mut Frame<'_>, app: &mut App, area: Rect) {
    draw_text(f, app, area);
}

fn draw_text(f: &mut Frame<'_>, app: &mut App, area: Rect) {
    use ratatui::widgets::{Table, Row, Cell};
    use ratatui::text::Span;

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
}
