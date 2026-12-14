use super::*;
use std::os::unix::fs::PermissionsExt;

fn pane(query: &str) -> Box<Node> {
    Box::new(Node::Pane(Pane {
        query: query.to_string(),
        refresh_seconds: None,
    }))
}

/// Today's three-pane tab: one wide pane over two side by side.
fn sample() -> Layout {
    Layout {
        tabs: vec![Tab {
            title: "Main".to_string(),
            root: Node::Rows(Split {
                ratio: 60,
                first: pane("active_connections"),
                second: Box::new(Node::Columns(Split {
                    ratio: 50,
                    first: pane("lock_info"),
                    second: Box::new(Node::Pane(Pane {
                        query: "database_sizes".to_string(),
                        refresh_seconds: Some(30),
                    })),
                })),
            }),
        }],
    }
}

#[test]
fn a_layout_round_trips_through_json() {
    let layout = sample();
    assert_eq!(Layout::from_json(&layout.to_json()), Ok(layout));
}

#[test]
fn the_module_example_parses() {
    let json = r#"{"tabs": [{"title": "Main", "root":
      {"rows": {"ratio": 60,
        "first": {"pane": {"query": "active_connections"}},
        "second": {"columns": {"ratio": 50,
          "first": {"pane": {"query": "lock_info"}},
          "second": {"pane": {"query": "database_sizes", "refresh_seconds": 30}}}}}}}]}"#;
    assert_eq!(Layout::from_json(json), Ok(sample()));
}

#[test]
fn panes_are_in_tree_order() {
    let layout = sample();
    let queries: Vec<_> = layout.tabs[0]
        .root
        .panes()
        .iter()
        .map(|p| p.query.as_str())
        .collect();
    assert_eq!(
        queries,
        ["active_connections", "lock_info", "database_sizes"]
    );
}

fn rejected(json: &str) -> String {
    Layout::from_json(json).expect_err(json)
}

#[test]
fn a_bad_layout_says_what_and_where() {
    let one = |root: &str| format!(r#"{{"tabs": [{{"title": "T", "root": {root}}}]}}"#);
    let p = r#"{"pane": {"query": "q"}}"#;
    for (json, expect) in [
        (r#"{"tabs": []}"#.to_string(), "no tabs"),
        (
            format!(r#"{{"tabs": [{{"title": " ", "root": {p}}}]}}"#),
            "tabs[0]: no title",
        ),
        (
            one(&format!(
                r#"{{"rows": {{"ratio": 0, "first": {p}, "second": {p}}}}}"#
            )),
            "tabs[0].root: ratio 0 is not 1 to 99",
        ),
        (
            one(&format!(
                r#"{{"rows": {{"ratio": 50, "first": {p}, "second": {{"columns": {{"ratio": 100, "first": {p}, "second": {p}}}}}}}}}"#
            )),
            "tabs[0].root.second: ratio 100 is not 1 to 99",
        ),
        (
            one(r#"{"pane": {"query": "q", "refresh_seconds": 0}}"#),
            "tabs[0].root: refresh_seconds must be at least 1",
        ),
        (one(r#"{"diagonal": {}}"#), "unknown variant `diagonal`"),
        (
            one(r#"{"pane": {"query": "q", "refresh": 5}}"#),
            "unknown field `refresh`",
        ),
        ("{".to_string(), "EOF"),
    ] {
        let error = rejected(&json);
        assert!(error.contains(expect), "{json}: {error}");
    }
}

#[test]
fn layout_names_stay_in_the_layouts_directory() {
    for name in ["ok", "my-layout_2"] {
        assert_eq!(check_name(name), Ok(()));
    }
    for name in ["", "../config", "a/b", "a.json", "white space"] {
        assert!(check_name(name).is_err(), "{name:?} accepted");
    }
}

#[test]
fn a_saved_layout_loads_and_is_private() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("layouts");
    save_to(&dir, "triage", &sample()).unwrap();
    let file = dir.join("triage.json");
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&file), 0o600);
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(load_from(&dir, "triage").unwrap(), Some(sample()));
    assert_eq!(load_from(&dir, "absent").unwrap(), None);
}

#[test]
fn a_broken_saved_layout_is_an_error_naming_its_file() {
    let home = tempfile::tempdir().unwrap();
    fs::write(home.path().join("bad.json"), r#"{"tabs": []}"#).unwrap();
    let error = load_from(home.path(), "bad").unwrap_err().to_string();
    assert!(
        error.contains("bad.json") && error.contains("no tabs"),
        "{error}"
    );
}

#[test]
fn an_invalid_layout_is_never_saved() {
    let home = tempfile::tempdir().unwrap();
    let empty = Layout { tabs: vec![] };
    assert!(save_to(home.path(), "empty", &empty).is_err());
    assert!(!home.path().join("empty.json").exists());
}
