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
    tab_row.push(Span::styled(" [Q] Queries (case matters). [q] Quits", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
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
    let queries = PredefinedQuery::all();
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
            let rows = app.dbclient.lock_info().unwrap_or_default();
            let header = Row::new(vec![
                Cell::from("pid"), Cell::from("age"), Cell::from("usename"), Cell::from("query"), Cell::from("mode"), Cell::from("locktype"), Cell::from("granted")
            ]);
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.pid.to_string()),
                Cell::from(row.age.as_str()),
                Cell::from(row.usename.as_str()),
                Cell::from(row.query.as_str()),
                Cell::from(row.mode.as_str()),
                Cell::from(row.locktype.as_str()),
                Cell::from(row.granted.to_string()),
            ]));
            let constraints = vec![Constraint::Length(16); 7];

            let table = Table::new(data_rows, constraints)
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
            let rows = app.dbclient.table_bloat().unwrap_or_default();
            let header = Row::new(vec![
                Cell::from("current_database"), Cell::from("schemaname"), Cell::from("tablename"), Cell::from("tbloat"), Cell::from("wastedbytes"), Cell::from("iname"), Cell::from("ibloat"), Cell::from("wastedibytes")
            ]);
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.current_database.as_str()),
                Cell::from(row.schemaname.as_str()),
                Cell::from(row.tablename.as_str()),
                Cell::from(row.tbloat.as_str()),
                Cell::from(row.wastedbytes.as_str()),
                Cell::from(row.iname.as_str()),
                Cell::from(row.ibloat.as_str()),
                Cell::from(row.wastedibytes.to_string()),
            ]));
            let constraints = vec![Constraint::Length(16); 8];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Table Bloat",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::ActiveConnections => {
            let rows = match app.dbclient.active_connections() {
                Ok(rows) => rows,
                Err(e) => {
                    eprintln!("active_connections error: {e}");
                    std::thread::sleep(std::time::Duration::from_secs(10));
                    return;
                }
            };
            let header = Row::new(vec![
                Cell::from("datname"), Cell::from("usename"), Cell::from("client_addr"), Cell::from("application_name"), Cell::from("state"), Cell::from("query_start"), Cell::from("query")
            ]);
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.datname.as_deref().unwrap_or_default()),
                Cell::from(row.usename.as_deref().unwrap_or_default()),
                Cell::from(row.client_addr.as_ref().map(|ip| ip.to_string()).unwrap_or_default()),
                Cell::from(row.application_name.as_deref().unwrap_or_default()),
                Cell::from(row.state.as_deref().unwrap_or_default()),
                Cell::from(row.query_start.map(|dt| dt.to_string()).unwrap_or_default()),
                Cell::from(row.query.as_deref().unwrap_or_default()),
            ]));
            let constraints = vec![Constraint::Length(16); 7];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Active Connections",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::DatabaseSizes => {
            let rows = app.dbclient.database_sizes().unwrap_or_default();
            let header = Row::new(vec![
                Cell::from("datname"), Cell::from("size")
            ]);
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.datname.as_str()),
                Cell::from(row.size.as_str()),
            ]));
            let constraints = vec![Constraint::Length(16); 2];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Database Sizes",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::LongRunningTransactions => {
            let rows = app.dbclient.long_running_transactions().unwrap_or_default();
            let header = Row::new(vec![
                Cell::from("datname"), Cell::from("pid"), Cell::from("usename"), Cell::from("state"), Cell::from("backend_xmin"), Cell::from("xact_start")
            ]);
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.datname.as_str()),
                Cell::from(row.pid.to_string()),
                Cell::from(row.usename.as_str()),
                Cell::from(row.state.as_str()),
                Cell::from(row.backend_xmin.map(|x| x.to_string()).unwrap_or_default()),
                Cell::from(row.xact_start.map(|dt| dt.to_string()).unwrap_or_default()),
            ]));
            let constraints = vec![Constraint::Length(16); 6];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Long Running Transactions",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        }
    }
}
