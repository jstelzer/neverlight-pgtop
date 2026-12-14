use super::*;
use crate::render_tests::{app_with, remote};
use PredefinedQuery::*;

/// A default-layout App saving its layouts in a directory of its own.
fn app() -> (App<'static>, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with(&remote(), "default");
    app.layouts_dir = dir.path().to_path_buf();
    (app, dir)
}

/// Type `keys`: characters as themselves, `\n` Enter, `\x1b` Esc, `\x08`
/// Backspace.
fn press(app: &mut App, keys: &str) {
    for c in keys.chars() {
        app.on_key_code(match c {
            '\n' => KeyCode::Enter,
            '\x1b' => KeyCode::Esc,
            '\x08' => KeyCode::Backspace,
            c => KeyCode::Char(c),
        });
    }
}

fn panes(app: &App) -> Vec<PredefinedQuery> {
    let tab = app.current_tab().expect("a pane tab");
    tab.panes.iter().map(|p| p.query).collect()
}

fn ratio(app: &App) -> u16 {
    match &app.layout.source.tabs[app.tabs.index].root {
        saved::Node::Rows(s) | saved::Node::Columns(s) => s.ratio,
        saved::Node::Pane(_) => 0,
    }
}

#[test]
fn w_enters_and_esc_leaves_without_quitting() {
    let (mut app, _dir) = app();
    press(&mut app, "w");
    assert_eq!(app.mode, Mode::Layout);
    press(&mut app, "\x1b");
    assert_eq!(app.mode, Mode::Normal);
    assert!(!app.should_quit);
}

#[test]
fn split_below_and_right_add_the_picked_query_after_the_pane() {
    let (mut app, _dir) = app();
    press(&mut app, "w2\n");
    assert_eq!(
        panes(&app),
        [
            ActiveConnections,
            ActiveConnections,
            LockInfo,
            DatabaseSizes
        ]
    );
    assert_eq!(app.focused_pane, 1, "the new pane has focus");
    press(&mut app, "3j\n");
    assert_eq!(app.focused_pane, 2);
    assert_eq!(panes(&app)[2], PredefinedQuery::ALL[1]);
    assert!(matches!(app.mode, Mode::Layout));
    press(&mut app, "2\x1b");
    assert_eq!(panes(&app).len(), 5, "Esc in the picker adds nothing");
}

#[test]
fn delete_pane_and_only_pane() {
    let (mut app, _dir) = app();
    press(&mut app, "wo0");
    assert_eq!(panes(&app), [ActiveConnections, DatabaseSizes]);
    press(&mut app, "1");
    assert_eq!(panes(&app), [DatabaseSizes]);
    press(&mut app, "0");
    assert_eq!(panes(&app), [DatabaseSizes], "a tab keeps its last pane");
    assert!(
        app.notice
            .as_deref()
            .is_some_and(|n| n.contains("only pane"))
    );
}

#[test]
fn next_and_previous_pane() {
    let (mut app, _dir) = app();
    press(&mut app, "wo");
    assert_eq!(app.focused_pane, 1);
    press(&mut app, "OO");
    assert_eq!(app.focused_pane, 2);
}

#[test]
fn taller_shorter_wider_narrower_move_the_nearest_split() {
    let (mut app, _dir) = app();
    let area = ratatui::layout::Rect::new(0, 0, 100, 40);
    let height = |app: &App| app.current_tab().unwrap().areas(area)[0].height;
    let before = height(&app);
    press(&mut app, "w^");
    assert_eq!(ratio(&app), 65);
    assert!(height(&app) > before);
    press(&mut app, "vv");
    assert_eq!(ratio(&app), 55);
    press(&mut app, "o}");
    let width = |app: &App| app.current_tab().unwrap().areas(area)[1].width;
    assert_eq!(width(&app), 55);
    press(&mut app, "{{");
    assert_eq!(width(&app), 45);
    press(&mut app, "O}");
    assert!(app.notice.as_deref().is_some_and(|n| n.contains("beside")));
}

#[test]
fn new_tab_asks_a_title_then_a_query() {
    let (mut app, _dir) = app();
    press(&mut app, "wt\n");
    assert!(app.notice.as_deref().is_some_and(|n| n.contains("title")));
    press(&mut app, "Swot\x08\x08\x08ide\nj\n");
    assert_eq!(app.layout.tabs.len(), 5);
    assert_eq!(app.tabs.titles[4], "Side");
    assert_eq!(app.tabs.titles[5], "Queries");
    assert_eq!(app.tabs.index, 4, "the new tab is shown");
    assert_eq!(panes(&app), [PredefinedQuery::ALL[1]]);
}

#[test]
fn delete_tab_but_not_the_last() {
    let (mut app, _dir) = app();
    app.tabs.index = 1;
    press(&mut app, "wT");
    let titles: Vec<_> = app.layout.tabs.iter().map(|t| t.title.as_str()).collect();
    assert_eq!(titles, ["Main", "Stats", "Health"]);
    assert_eq!(app.tabs.index, 0);
    press(&mut app, "TTT");
    assert_eq!(app.layout.tabs.len(), 1);
    assert!(
        app.notice
            .as_deref()
            .is_some_and(|n| n.contains("only tab"))
    );
}

#[test]
fn save_load_and_delete_layouts() {
    let (mut app, dir) = app();
    press(&mut app, "w1s");
    assert_eq!(
        app.mode,
        Mode::Prompt {
            purpose: Prompt::SaveAs,
            input: "default".to_string()
        }
    );
    press(&mut app, &"\x08".repeat(7));
    press(&mut app, "../x\n");
    assert!(
        app.notice
            .as_deref()
            .is_some_and(|n| n.contains("letters, digits"))
    );
    press(&mut app, "s\x08\x08\x08\x08\x08\x08\x08wow\n");
    assert_eq!(app.notice.as_deref(), Some("saved layout wow"));
    assert_eq!(app.layout_name, "wow");
    assert!(dir.path().join("wow.json").exists());

    // Load lists built-ins and saved layouts: default, minimal, wow.
    press(&mut app, "l\n");
    assert_eq!(app.layout_name, "default");
    assert_eq!(panes(&app).len(), 3);
    press(&mut app, "ljj\n");
    assert_eq!(app.layout_name, "wow");
    assert_eq!(panes(&app), [ActiveConnections]);

    press(&mut app, "d\nn");
    assert!(dir.path().join("wow.json").exists(), "n keeps it");
    press(&mut app, "d\ny");
    assert!(!dir.path().join("wow.json").exists());
    press(&mut app, "d");
    assert_eq!(app.notice.as_deref(), Some("no saved layouts"));
}

#[test]
fn help_lists_the_keys_until_any_key() {
    let (mut app, _dir) = app();
    press(&mut app, "w?");
    assert_eq!(app.mode, Mode::Help);
    press(&mut app, "x");
    assert_eq!(app.mode, Mode::Layout);
}

#[test]
fn the_queries_tab_has_no_panes_to_change() {
    let (mut app, _dir) = app();
    app.tabs.index = app.layout.tabs.len();
    let before = app.layout.clone();
    press(&mut app, "w2^0T");
    assert_eq!(app.layout, before);
    assert!(
        app.notice
            .as_deref()
            .is_some_and(|n| n.contains("Queries tab"))
    );
}

#[test]
fn rebound_keys_act_and_the_defaults_dont() {
    let (mut app, _dir) = app();
    let overrides = [("split_below".to_string(), "x".to_string())].into();
    app.keys = crate::keys::LayoutKeys::from_config(&overrides).expect("valid");
    press(&mut app, "w2");
    assert_eq!(app.mode, Mode::Layout, "2 is no longer bound");
    press(&mut app, "x\n");
    assert_eq!(panes(&app).len(), 4);
}
