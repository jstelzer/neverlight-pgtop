use crate::app::App;
use ratatui::{
    layout::{Constraint, Layout, Rect, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Tabs, Table, Row, Cell, Paragraph},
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
    let items: Vec<Line> = (start..end).map(|i| {
        let q = &queries[i];
        if i == sel {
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
    
    match app.selected_query {
        PredefinedQuery::LockInfo => {
            // TODO: These headers should come from the metadata in the query being executed.
            // We can get at them via the  field_metadata on the query. It will return a list of 
            // FieldMetadata objects, which have a name field. and a type field. For the headers, we only need the name.

            if let Some(rows) = &app.lock_info_rows {
                // Dynamically generate headers from field metadata
                let header = Row::new(
                    clorinde::queries::lock_info::LockInfo::field_metadata()
                        .iter()
                        .map(|meta| Cell::from(meta.name))
                        .collect::<Vec<_>>()
                );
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
            } else {
                let para = Paragraph::new("Loading lock info...")
                    .block(Block::default().borders(Borders::ALL).title("Postgres Locks"))
                    .alignment(Alignment::Left);
                f.render_widget(para, area);
            }
        },
        _ => todo!(),
    }
}
