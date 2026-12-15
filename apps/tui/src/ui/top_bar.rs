//! The top bar: who and where, the server's version and rates, and its
//! health at a glance.

use super::*;

// Top bar with cluster chrome
pub(super) fn render_top_bar(f: &mut Frame<'_>, app: &App, area: Rect) {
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
    spans.extend(conn.transport_span());
    // Down, the link's state says why and when it tries again, live; the
    // last failed sample's message would only repeat it, older.
    match app.link_status() {
        neverlight_pgtop_core::link::Status::Connected => spans.extend(conn.problem_span()),
        down => spans.push(Span::styled(
            format!(" {down} "),
            Style::default()
                .fg(Color::White)
                .bg(Color::Red)
                .add_modifier(Modifier::BOLD),
        )),
    }
    spans.extend(conn.sessions_span());
    if let Some(version) = &conn.version {
        spans.push(Span::styled(
            format!(" | PG {}", version),
            Style::default().fg(Color::Green),
        ));
    }

    // Add live stats if available
    let rates = [
        ("TPS", conn.tps.map(crate::rates::format_rate)),
        ("RPS", conn.qps.map(crate::rates::format_rate)),
        ("WAL", conn.wal_per_s.map(crate::rates::format_bytes_rate)),
    ];
    for (name, rate) in rates {
        let Some(rate) = rate else { continue };
        let style = Style::default().fg(Color::Yellow);
        spans.push(Span::styled(format!(" | {name}: {rate}"), style));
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

    // Refresh intervals, and whether a query is on the server now.
    let running = if app.queries_running() { "⟳" } else { "○" };
    spans.push(Span::styled(
        format!(
            " | Q:{}s S:{}s {running}",
            app.timing_config.query_refresh_seconds, app.timing_config.stats_refresh_seconds,
        ),
        Style::default().fg(Color::Gray),
    ));

    let status_line = Paragraph::new(Line::from(spans))
        .style(Style::default().bg(Color::DarkGray))
        .alignment(Alignment::Left);

    f.render_widget(status_line, area);
}
