//! The help modal (`?`).

use super::*;

// Help modal component
pub(super) fn draw_help_modal(f: &mut Frame<'_>) {
    let area = centered_rect(70, 80, f.area());

    let help_text = vec![
        Line::from(vec![Span::styled(
            "neverlight-pgtop Help - Multi-Pane Layout",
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
        Line::from("  The layout's tabs (--layout), then Queries (modal)"),
        Line::from("  w           Layout mode: edit tabs and panes, save,"),
        Line::from("              load; ? there lists its keys, Esc leaves"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Navigation:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from("  ←→          Switch tabs"),
        Line::from("  Tab         Next pane (all tabs but Queries)"),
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
        Line::from("  r           Totals / per-second rates (counters)"),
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
        Line::from("  Q/Esc       Quit neverlight-pgtop"),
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
