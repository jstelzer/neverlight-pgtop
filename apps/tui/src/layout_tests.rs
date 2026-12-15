use super::*;
use ratatui::layout::Layout as RatatuiLayout;

fn default() -> Layout {
    built_in("default").expect("built in").expect("valid")
}

/// The three-pane geometry neverlight-pgtop drew before layouts, kept as the oracle:
/// 60% on top, the rest split in half.
fn before_layouts(area: Rect) -> Vec<Rect> {
    let rows = RatatuiLayout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);
    let bottom = RatatuiLayout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(rows[1]);
    vec![rows[0], bottom[0], bottom[1]]
}

#[test]
fn the_default_layout_is_the_tabs_it_always_had() {
    let tabs: Vec<(String, Vec<PredefinedQuery>)> = default()
        .tabs
        .iter()
        .map(|t| (t.title.clone(), t.panes.iter().map(|p| p.query).collect()))
        .collect();
    use PredefinedQuery::*;
    assert_eq!(
        tabs,
        [
            ("Main", vec![ActiveConnections, LockInfo, DatabaseSizes]),
            (
                "Activity",
                vec![SlowQueries, LongRunningTransactions, IdleInTransaction]
            ),
            ("Stats", vec![HighIOTables, CheckpointStats, IoStats]),
            (
                "Health",
                vec![WraparoundRisk, ReplicationSlots, XminHorizon]
            ),
        ]
        .map(|(t, q)| (t.to_string(), q))
    );
    for tab in default().tabs {
        assert!(tab.panes.iter().all(|p| p.refresh_seconds.is_none()));
        for (w, h) in [(240, 56), (80, 20), (133, 41), (7, 5)] {
            let area = Rect::new(0, 4, w, h);
            assert_eq!(
                tab.areas(area),
                before_layouts(area),
                "{} at {w}x{h}",
                tab.title
            );
        }
    }
}

#[test]
fn the_minimal_layout_is_one_slow_pane() {
    let minimal = built_in("minimal").expect("built in").expect("valid");
    assert_eq!(minimal.tabs.len(), 1);
    assert_eq!(
        minimal.tabs[0].panes,
        [PaneSpec {
            query: PredefinedQuery::ActiveConnections,
            refresh_seconds: Some(30),
        }]
    );
    let area = Rect::new(0, 0, 100, 40);
    assert_eq!(minimal.tabs[0].areas(area), [area]);
}

#[test]
fn every_built_in_layout_is_valid() {
    for (name, _) in BUILT_IN {
        built_in(name).expect("listed").expect("valid");
    }
}

#[test]
fn every_query_key_names_its_query() {
    for query in PredefinedQuery::ALL {
        assert_eq!(PredefinedQuery::from_key(query.key()), Some(*query));
    }
    assert_eq!(PredefinedQuery::from_key("Active Connections"), None);
}

fn layout_json(root: &str) -> String {
    format!(r#"{{"tabs": [{{"title": "T", "root": {root}}}]}}"#)
}

#[test]
fn an_unknown_query_is_an_error_saying_where() {
    let json = layout_json(
        r#"{"columns": {"ratio": 30, "first": {"pane": {"query": "lock_info"}},
            "second": {"pane": {"query": "lock_infos"}}}}"#,
    );
    let checked = saved::Layout::from_json(&json).expect("shape is fine");
    assert_eq!(
        resolve(&checked),
        Err(r#"tabs[0].root.second: no query named "lock_infos""#.to_string())
    );
}

#[test]
fn panes_tile_their_tab() {
    let json = layout_json(
        r#"{"columns": {"ratio": 30,
            "first": {"pane": {"query": "lock_info"}},
            "second": {"rows": {"ratio": 25,
                "first": {"pane": {"query": "slow_queries"}},
                "second": {"pane": {"query": "lock_info", "refresh_seconds": 9}}}}}}"#,
    );
    let tab = resolve(&saved::Layout::from_json(&json).expect("valid"))
        .expect("resolves")
        .tabs
        .remove(0);
    let areas = tab.areas(Rect::new(0, 0, 100, 40));
    assert_eq!(
        areas,
        [
            Rect::new(0, 0, 30, 40),
            Rect::new(30, 0, 70, 10),
            Rect::new(30, 10, 70, 30),
        ]
    );
    assert_eq!(tab.panes[2].refresh_seconds, Some(9));
}

#[test]
fn a_saved_layout_replaces_the_built_in_of_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let mine = layout_json(r#"{"pane": {"query": "blocking_chains"}}"#);
    std::fs::write(dir.path().join("default.json"), &mine).unwrap();
    let loaded = load_in(dir.path(), "default").expect("loads");
    assert_eq!(
        loaded.tabs[0].panes[0].query,
        PredefinedQuery::BlockingChains
    );
    assert_eq!(load_in(dir.path(), "minimal"), built_in("minimal").unwrap());
}

#[test]
fn a_missing_or_broken_layout_is_an_error_not_the_default() {
    let dir = tempfile::tempdir().unwrap();
    let missing = load_in(dir.path(), "nope").unwrap_err();
    assert!(missing.contains("no layout \"nope\"") && missing.contains("default, minimal"));
    std::fs::write(
        dir.path().join("typo.json"),
        layout_json(r#"{"pane": {"query": "nope"}}"#),
    )
    .unwrap();
    let typo = load_in(dir.path(), "typo").unwrap_err();
    assert!(
        typo.contains("typo.json") && typo.contains("no query named"),
        "{typo}"
    );
    assert!(load_in(dir.path(), "../config").is_err());
}

#[test]
fn borders_are_where_the_halves_meet_innermost_first() {
    let main = &default().tabs[0];
    let area = Rect::new(0, 4, 100, 40);
    let panes = main.areas(area);
    let borders = main.borders(area);
    assert_eq!(borders.len(), 2);
    let (root, bottom) = (&borders[0], &borders[1]);
    assert_eq!(root.path, []);
    assert_eq!(root.lines, (panes[0].bottom() - 1, panes[1].y));
    assert_eq!(bottom.path, [Side::Second]);
    assert_eq!(bottom.lines, (panes[1].right() - 1, panes[2].x));

    // On the top pane's bottom edge: the root split.
    assert_eq!(main.border_at(area, 10, root.lines.0), Some(root.clone()));
    // Where the bottom panes meet, even on the row they share with the
    // root's border: the inner split.
    assert_eq!(
        main.border_at(area, bottom.lines.1, root.lines.1),
        Some(bottom.clone())
    );
    // The bottom split's column runs only through the bottom panes: on it
    // inside the top pane is the top pane.
    assert_eq!(main.border_at(area, bottom.lines.1, 10), None);
    assert_eq!(main.pane_at(area, bottom.lines.1, 10), Some(0));
    // Inside a pane: no border, and the pane.
    assert_eq!(main.border_at(area, 10, 10), None);
    assert_eq!(main.pane_at(area, 10, 10), Some(0));
    assert_eq!(main.pane_at(area, 99, 43), Some(2));
    assert_eq!(main.pane_at(area, 10, 2), None);
}

#[test]
fn a_border_moved_to_a_line_gives_first_that_share() {
    let main = &default().tabs[0];
    let area = Rect::new(0, 4, 100, 40);
    let root = main.borders(area).remove(0);
    // 10 rows of 40 down: a quarter.
    assert_eq!(root.ratio_at(0, 4 + 9), 25);
    assert_eq!(root.ratio_at(0, 4), 3);
    assert_eq!(root.ratio_at(0, 100), 100);
    let bottom = main.borders(area).remove(1);
    assert_eq!(bottom.ratio_at(69, 0), 70);
}
