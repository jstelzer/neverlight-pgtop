use crate::app::App;
use tui::{
    backend::Backend,
    layout::{Constraint, Layout, Rect},

    style::{Color, Modifier, Style},

    text::{Span, Spans},

    widgets::{
        Block, Borders, Tabs,
    },
    Frame,
};

pub fn draw<B: Backend>(f: &mut Frame<B>, app: &mut App) {
    let cells = Layout::default()
        .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(f.size());
    let titles = app
        .tabs
        .titles
        .iter()
        .map(|t| Spans::from(Span::styled(*t, Style::default().fg(Color::Green))))
        .collect();
    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title(app.title))
        .highlight_style(Style::default().fg(Color::Yellow))
        .select(app.tabs.index);
    f.render_widget(tabs, cells[0]);
    match app.tabs.index {
        0 => draw_first_tab(f, app, cells[1]),
        _ => {}
    };
}

fn draw_first_tab<B>(f: &mut Frame<B>, app: &mut App, area: Rect)
where
    B: Backend,
{
    draw_text(f, app, area);
}

fn draw_text<B>(f: &mut Frame<B>, app: &mut App, area: Rect)
where
    B: Backend,
{
    use tui::widgets::{Table, Row, Cell};
    use tui::text::Span;

    let lock_info = app.pgclient.get_lock_info().expect("error unwrapping rows");

    let header_cells = [
        "pid", "username", "age", "mode", "locktype", "granted"
    ].iter().map(|h| Cell::from(Span::styled(*h, Style::default().add_modifier(Modifier::BOLD))));
    let header = Row::new(header_cells)
        .style(Style::default().fg(Color::Magenta))
        .bottom_margin(1);

    let rows = lock_info.into_iter().map(|row| {
        Row::new(vec![
            Cell::from(row.pid.to_string()),
            Cell::from(row.usename),
            Cell::from(row.age),
            Cell::from(row.mode),
            Cell::from(row.locktype),
            Cell::from(format!("{}", row.granted)),
        ])
    });

    let table = Table::new(rows)
        .header(header)
        .block(Block::default().borders(Borders::ALL).title(Span::styled(
            "Postgres Locks",
            Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        )))
        .widths(&[
            Constraint::Length(8),      // pid
            Constraint::Length(14),     // username
            Constraint::Length(16),     // age
            Constraint::Length(12),     // mode
            Constraint::Length(14),     // locktype
            Constraint::Length(8),      // granted
        ])
        .column_spacing(2)
        .highlight_style(Style::default().add_modifier(Modifier::BOLD));

    f.render_widget(table, area);
}


