use super::*;
use crate::layout::resolve;
use crate::render_tests::{app_with, remote};

/// An App showing `json`'s layout.
fn app_showing(json: &str) -> App<'static> {
    let mut app = app_with(&remote(), "default");
    let layout = pgtop_core::layout::Layout::from_json(json).expect("valid");
    app.layout = resolve(&layout).expect("resolves");
    app.tabs.titles = app.layout.tabs.iter().map(|t| t.title.clone()).collect();
    app.tabs.titles.push("Queries".to_string());
    app
}

#[test]
fn focus_cycles_through_the_tabs_panes_in_order() {
    let mut app = app_with(&remote(), "default");
    let mut seen = vec![app.focused_pane];
    for _ in 0..3 {
        app.focus_next_pane();
        seen.push(app.focused_pane);
    }
    assert_eq!(seen, [0, 1, 2, 0]);
    app.focus_previous_pane();
    assert_eq!(app.focused_pane, 2);
    app.on_right();
    assert_eq!(app.focused_pane, 0, "a new tab starts on its first pane");

    let mut minimal = app_with(&remote(), "minimal");
    minimal.focus_next_pane();
    minimal.focus_previous_pane();
    assert_eq!(minimal.focused_pane, 0);
    minimal.on_right();
    assert!(minimal.on_queries_tab(), "minimal's second tab is Queries");
    minimal.focus_next_pane();
    assert_eq!(minimal.focused_pane, 0);
}

fn wanted_panes(app: &App) -> Vec<(Consumer, Option<(Job, u32)>)> {
    app.desired()
        .into_iter()
        .filter(|(c, _)| matches!(c, Consumer::Pane(_)))
        .collect()
}

#[test]
fn panes_sharing_a_query_share_its_shortest_interval() {
    let app = app_showing(
        r#"{"tabs": [{"title": "T", "root": {"rows": {"ratio": 50,
            "first": {"pane": {"query": "lock_info", "refresh_seconds": 9}},
            "second": {"columns": {"ratio": 50,
                "first": {"pane": {"query": "lock_info", "refresh_seconds": 3}},
                "second": {"pane": {"query": "slow_queries"}}}}}}}]}"#,
    );
    let base = app.timing_config.query_refresh_seconds;
    let lock = Job::Query(PredefinedQuery::LockInfo);
    let slow = Job::Query(PredefinedQuery::SlowQueries);
    assert_eq!(
        wanted_panes(&app),
        [
            (Consumer::Pane(0), Some((lock, 3))),
            (Consumer::Pane(1), Some((lock, 3))),
            (Consumer::Pane(2), Some((slow, base))),
        ]
    );
}

#[test]
fn a_tab_with_fewer_panes_stops_the_others() {
    let mut app = app_with(&remote(), "default");
    let three = wanted_panes(&app);
    assert_eq!(three.len(), 3);
    for (consumer, want) in three {
        app.wanted.insert(consumer, want.expect("wanted"));
    }
    // The Queries tab has no panes: all three are dropped.
    app.tabs.index = app.layout.tabs.len();
    let none: Vec<_> = (0..3).map(|i| (Consumer::Pane(i), None)).collect();
    assert_eq!(wanted_panes(&app), none);
}
