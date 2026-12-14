use super::*;

fn pane(query: &str) -> Pane {
    Pane {
        query: query.to_string(),
        refresh_seconds: None,
    }
}

/// One tab: a over (b beside c), as the default tabs are.
fn three() -> Layout {
    Layout::from_json(
        r#"{"tabs": [{"title": "T", "root": {"rows": {"ratio": 60,
            "first": {"pane": {"query": "a"}},
            "second": {"columns": {"ratio": 50,
                "first": {"pane": {"query": "b"}},
                "second": {"pane": {"query": "c"}}}}}}}]}"#,
    )
    .expect("valid")
}

fn queries(layout: &Layout, tab: usize) -> Vec<String> {
    layout.tabs[tab]
        .root
        .panes()
        .iter()
        .map(|p| p.query.clone())
        .collect()
}

fn ratios(node: &Node) -> Vec<u16> {
    match node {
        Node::Pane(_) => vec![],
        Node::Rows(s) | Node::Columns(s) => {
            let mut r = vec![s.ratio];
            r.extend(ratios(&s.first));
            r.extend(ratios(&s.second));
            r
        }
    }
}

#[test]
fn a_split_puts_the_new_pane_right_after_the_old() {
    let mut layout = three();
    assert_eq!(layout.split_pane(0, 1, Axis::Rows, pane("n")), Ok(2));
    assert_eq!(queries(&layout, 0), ["a", "b", "n", "c"]);
    assert_eq!(ratios(&layout.tabs[0].root), [60, 50, 50]);
    let Node::Rows(top) = &layout.tabs[0].root else {
        panic!("root is still rows")
    };
    let Node::Columns(bottom) = &*top.second else {
        panic!("bottom is still columns")
    };
    assert!(matches!(&*bottom.first, Node::Rows(_)), "b split into rows");
    layout.check().expect("still valid");
}

#[test]
fn removing_a_pane_gives_its_space_to_its_sibling() {
    let mut layout = three();
    layout.remove_pane(0, 0).expect("removes a");
    assert_eq!(queries(&layout, 0), ["b", "c"]);
    assert!(matches!(layout.tabs[0].root, Node::Columns(_)));

    let mut layout = three();
    layout.remove_pane(0, 2).expect("removes c");
    assert_eq!(queries(&layout, 0), ["a", "b"]);
    assert_eq!(ratios(&layout.tabs[0].root), [60]);
}

#[test]
fn a_tabs_last_pane_stays() {
    let mut layout = three();
    layout.only_pane(0, 1).expect("keeps b");
    assert_eq!(queries(&layout, 0), ["b"]);
    let before = layout.clone();
    let refused = layout.remove_pane(0, 0).unwrap_err();
    assert!(refused.contains("only pane"), "{refused}");
    assert_eq!(layout, before);
}

#[test]
fn resizing_moves_the_nearest_split_that_way() {
    // b is in the bottom row: taller takes height from a.
    let mut layout = three();
    layout.resize_pane(0, 1, Axis::Rows, true).expect("taller");
    assert_eq!(ratios(&layout.tabs[0].root), [55, 50]);
    // a is first: taller gives it more.
    layout.resize_pane(0, 0, Axis::Rows, true).expect("taller");
    assert_eq!(ratios(&layout.tabs[0].root), [60, 50]);
    // b is first of the columns: wider grows it, c wider shrinks it.
    layout
        .resize_pane(0, 1, Axis::Columns, true)
        .expect("wider");
    assert_eq!(ratios(&layout.tabs[0].root), [60, 55]);
    layout
        .resize_pane(0, 2, Axis::Columns, true)
        .expect("wider");
    assert_eq!(ratios(&layout.tabs[0].root), [60, 50]);
    layout
        .resize_pane(0, 2, Axis::Rows, false)
        .expect("shorter");
    assert_eq!(ratios(&layout.tabs[0].root), [65, 50]);
}

#[test]
fn resizing_stops_short_of_hiding_a_pane() {
    let mut layout = three();
    for _ in 0..30 {
        layout.resize_pane(0, 0, Axis::Rows, true).expect("taller");
    }
    assert_eq!(ratios(&layout.tabs[0].root)[0], 100 - MIN_SHARE);
    for _ in 0..30 {
        layout
            .resize_pane(0, 0, Axis::Rows, false)
            .expect("shorter");
    }
    assert_eq!(ratios(&layout.tabs[0].root)[0], MIN_SHARE);
    layout.check().expect("still valid");
}

#[test]
fn a_resize_with_no_split_that_way_is_an_error() {
    let mut layout = three();
    // a spans the full width: nothing beside it.
    assert!(layout.resize_pane(0, 0, Axis::Columns, true).is_err());
    layout.only_pane(0, 0).expect("only a");
    assert!(layout.resize_pane(0, 0, Axis::Rows, true).is_err());
    assert!(layout.resize_pane(0, 3, Axis::Rows, true).is_err());
}

#[test]
fn tabs_come_and_go_but_one_stays() {
    let mut layout = three();
    assert_eq!(layout.add_tab(" New ", pane("n")), Ok(1));
    assert_eq!(layout.tabs[1].title, "New");
    assert!(layout.add_tab("  ", pane("n")).is_err());
    layout.remove_tab(0).expect("removes the first");
    assert_eq!(queries(&layout, 0), ["n"]);
    assert!(layout.remove_tab(0).is_err());
    assert!(layout.remove_tab(5).is_err());
}

#[test]
fn saved_layouts_are_listed_and_deleted() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("layouts");
    assert_eq!(crate::layout::list_in(&dir).unwrap(), Vec::<String>::new());
    for name in ["zeta", "alpha"] {
        crate::layout::save_to(&dir, name, &three()).unwrap();
    }
    std::fs::write(dir.join("notes.txt"), "not a layout").unwrap();
    assert_eq!(crate::layout::list_in(&dir).unwrap(), ["alpha", "zeta"]);
    crate::layout::delete_in(&dir, "zeta").unwrap();
    assert_eq!(crate::layout::list_in(&dir).unwrap(), ["alpha"]);
    assert!(crate::layout::delete_in(&dir, "../config").is_err());
}

#[test]
fn a_split_is_set_by_its_path_within_bounds() {
    let mut layout = three();
    layout.set_ratio(0, &[], 70).expect("the root");
    layout
        .set_ratio(0, &[Side::Second], 30)
        .expect("the columns");
    assert_eq!(ratios(&layout.tabs[0].root), [70, 30]);
    layout.set_ratio(0, &[Side::Second], 0).expect("clamped");
    layout.set_ratio(0, &[], 100).expect("clamped");
    assert_eq!(ratios(&layout.tabs[0].root), [100 - MIN_SHARE, MIN_SHARE]);
    let before = layout.clone();
    assert!(
        layout.set_ratio(0, &[Side::First], 50).is_err(),
        "a is a pane"
    );
    assert!(
        layout
            .set_ratio(0, &[Side::Second, Side::First, Side::First], 50)
            .is_err()
    );
    assert!(layout.set_ratio(1, &[], 50).is_err());
    assert_eq!(layout, before);
}
