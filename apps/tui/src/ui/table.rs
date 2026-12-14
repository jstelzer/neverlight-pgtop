//! Query results as tables: a pane's, and the Queries tab's single one.

use super::*;

// Single-pane version for Queries tab
pub(super) fn render_generic_table_single(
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
        &result.title(),
    );
}

// Render table for a specific pane
pub(super) fn render_pane_table(
    f: &mut Frame<'_>,
    app: &App,
    area: Rect,
    result: &crate::query_system::QueryResult,
    pane: usize,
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
            format!("🔍 {}", result.title())
        } else {
            result.title()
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
    render_rows(f, area, result, header, &view, &result.title());
}

/// Where a pane's table is scrolled to, and whether it has focus.
#[derive(Clone, Copy)]
pub(super) struct PaneView {
    visible_rows: usize,
    table_scroll: usize,
    selected_row: usize,
    is_focused: bool,
}

pub(super) fn render_rows(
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

// Single-pane table for the Queries tab
pub(super) fn render_rows_single(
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
