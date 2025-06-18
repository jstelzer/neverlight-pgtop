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
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.lock_info())
                .unwrap();
            let header = Row::new(crate::pgutils::LockInfo::HEADERS.iter().copied().map(Cell::from));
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
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.table_bloat())
                .unwrap();
            let header = Row::new(crate::pgutils::TableBloat::HEADERS.iter().copied().map(Cell::from));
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
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.active_connections())
                .unwrap();
            let header = Row::new(crate::pgutils::ActiveConnection::HEADERS.iter().copied().map(Cell::from));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.datname.as_deref().unwrap()),
                Cell::from(row.usename.as_deref().unwrap()),
                Cell::from(row.client_addr.as_ref().map(|ip| ip.to_string()).unwrap()),
                Cell::from(row.application_name.as_deref().unwrap()),
                Cell::from(row.state.as_deref().unwrap()),
                Cell::from(row.query_start.map(|dt| dt.to_string()).unwrap()),
                Cell::from(row.query.as_deref().unwrap()),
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
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.database_sizes())
                .unwrap();
            let header = Row::new(crate::pgutils::DatabaseSize::HEADERS.iter().copied().map(Cell::from));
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
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.long_running_transactions())
                .unwrap();
            let header = Row::new(crate::pgutils::LongRunningTransaction::HEADERS.iter().copied().map(Cell::from));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.datname.as_str()),
                Cell::from(row.pid.to_string()),
                Cell::from(row.usename.as_str()),
                Cell::from(row.state.as_str()),
                Cell::from(row.backend_xmin.map(|x| x.to_string()).unwrap()),
                Cell::from(row.xact_start.map(|dt| dt.to_string()).unwrap()),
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
        },
        PredefinedQuery::IdleInTransaction => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.idle_in_transaction())
                .unwrap();
            let header = Row::new([
                "datname", "pid", "usename", "application_name", "client_addr", "state", "xact_start", "query"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.datname.as_deref().unwrap()),
                Cell::from(row.pid.to_string()),
                Cell::from(row.usename.as_deref().unwrap()),
                Cell::from(row.application_name.as_deref().unwrap()),
                Cell::from(row.client_addr.as_deref().unwrap()),
                Cell::from(row.state.as_deref().unwrap()),
                Cell::from(row.xact_start.map(|dt| dt.to_string()).unwrap()),
                Cell::from(row.query.as_deref().unwrap()),
            ]));
            let constraints = vec![Constraint::Length(16); 8];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Idle in Transaction",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::SlowQueries => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.slow_queries())
                .unwrap();
            let header = Row::new([
                "pid", "usename", "datname", "state", "query_start", "duration", "query"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.pid.to_string()),
                Cell::from(row.usename.as_deref().unwrap()),
                Cell::from(row.datname.as_deref().unwrap()),
                Cell::from(row.state.as_deref().unwrap()),
                Cell::from(row.query_start.map(|dt| dt.to_string()).unwrap()),
                Cell::from(row.duration.as_deref().unwrap()),
                Cell::from(row.query.as_deref().unwrap()),
            ]));
            let constraints = vec![Constraint::Length(16); 7];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Slow Queries",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::HighIOTables => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.high_io_tables())
                .unwrap();
            let header = Row::new([
                "table", "seq_scan", "idx_scan", "n_tup_ins", "n_tup_upd", "n_tup_del"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.table.as_str()),
                Cell::from(row.seq_scan.to_string()),
                Cell::from(row.idx_scan.to_string()),
                Cell::from(row.n_tup_ins.to_string()),
                Cell::from(row.n_tup_upd.to_string()),
                Cell::from(row.n_tup_del.to_string()),
            ]));
            let constraints = vec![Constraint::Length(16); 6];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "High IO Tables",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::TempFileUsage => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.temp_file_usage())
                .unwrap();
            let header = Row::new([
                "datname", "pid", "usename", "query", "temp_files", "temp_bytes"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.datname.as_deref().unwrap()),
                Cell::from(row.pid.to_string()),
                Cell::from(row.usename.as_deref().unwrap()),
                Cell::from(row.query.as_deref().unwrap()),
                Cell::from(row.temp_files.to_string()),
                Cell::from(row.temp_bytes.to_string()),
            ]));
            let constraints = vec![Constraint::Length(16); 6];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Temp File Usage",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::AutovacuumStats => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.autovacuum_stats())
                .unwrap();
            let header = Row::new([
                "relname", "last_autovacuum", "last_autoanalyze", "n_live_tup", "n_dead_tup"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.relname.as_str()),
                Cell::from(row.last_autovacuum.map(|dt| dt.to_string()).unwrap()),
                Cell::from(row.last_autoanalyze.map(|dt| dt.to_string()).unwrap()),
                Cell::from(row.n_live_tup.to_string()),
                Cell::from(row.n_dead_tup.to_string()),
            ]));
            let constraints = vec![Constraint::Length(16); 5];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Autovacuum Stats",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::ConfigCheck => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.config_check())
                .unwrap();
            let header = Row::new(["name", "setting"].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.name.as_str()),
                Cell::from(row.setting.as_str()),
            ]));
            let constraints = vec![Constraint::Length(32), Constraint::Length(32)];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Config Check (SHOW ALL)",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::BgWriterStats => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.bg_writer_stats())
                .unwrap();
            let header = Row::new([
                "checkpoints_timed", "checkpoints_req", "checkpoint_write_time", "checkpoint_sync_time", "buffers_checkpoint", "buffers_clean", "maxwritten_clean", "buffers_backend", "buffers_alloc"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.checkpoints_timed.to_string()),
                Cell::from(row.checkpoints_req.to_string()),
                Cell::from(row.checkpoint_write_time.to_string()),
                Cell::from(row.checkpoint_sync_time.to_string()),
                Cell::from(row.buffers_checkpoint.to_string()),
                Cell::from(row.buffers_clean.to_string()),
                Cell::from(row.maxwritten_clean.to_string()),
                Cell::from(row.buffers_backend.to_string()),
                Cell::from(row.buffers_alloc.to_string()),
            ]));
            let constraints = vec![Constraint::Length(16); 9];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Background Writer Stats",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::CheckpointStats => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.checkpoint_stats())
                .unwrap();
            let header = Row::new([
                "checkpoints_timed", "checkpoints_req", "checkpoint_write_time", "checkpoint_sync_time", "buffers_checkpoint", "buffers_clean", "maxwritten_clean", "buffers_backend", "buffers_alloc"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.checkpoints_timed.to_string()),
                Cell::from(row.checkpoints_req.to_string()),
                Cell::from(row.checkpoint_write_time.to_string()),
                Cell::from(row.checkpoint_sync_time.to_string()),
                Cell::from(row.buffers_checkpoint.to_string()),
                Cell::from(row.buffers_clean.to_string()),
                Cell::from(row.maxwritten_clean.to_string()),
                Cell::from(row.buffers_backend.to_string()),
                Cell::from(row.buffers_alloc.to_string()),
            ]));
            let constraints = vec![Constraint::Length(16); 9];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Checkpoint Stats",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::IndexBloat => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.index_bloat())
                .unwrap();
            let header = Row::new([
                "schema_name", "index_name", "index_size", "idx_scan", "idx_tup_read", "idx_tup_fetch"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.schema_name.as_str()),
                Cell::from(row.index_name.as_str()),
                Cell::from(row.index_size.as_str()),
                Cell::from(row.idx_scan.to_string()),
                Cell::from(row.idx_tup_read.to_string()),
                Cell::from(row.idx_tup_fetch.to_string()),
            ]));
            let constraints = vec![Constraint::Length(16); 6];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "Index Bloat",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        },
        PredefinedQuery::ToastUsage => {
            let rows = tokio::runtime::Handle::current()
                .block_on(app.dbclient.toast_usage())
                .unwrap();
            let header = Row::new([
                "table_name", "toast_table_oid", "toast_table_size"
            ].iter().map(|&h| Cell::from(h)));
            let data_rows = rows.iter().map(|row| Row::new(vec![
                Cell::from(row.table_name.as_str()),
                Cell::from(row.toast_table_oid.to_string()),
                Cell::from(row.toast_table_size.as_str()),
            ]));
            let constraints = vec![Constraint::Length(16); 3];
            let table = Table::new(data_rows, constraints)
                .header(header)
                .block(Block::default().title(Span::styled(
                    "TOAST Usage",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )))
                .column_spacing(2)
                .row_highlight_style(Style::default().add_modifier(Modifier::BOLD));
            f.render_widget(table, area);
        }
    }
}
