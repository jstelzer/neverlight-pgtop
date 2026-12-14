use super::*;
use crate::render_tests::{app_with, remote};
use crossterm::event::KeyModifiers;
use ratatui::layout::Rect;

const AREA: Rect = Rect::new(0, 4, 100, 40);

fn app() -> App<'static> {
    let mut app = app_with(&remote(), "default");
    app.pane_area = AREA;
    app
}

fn mouse(app: &mut App, kind: MouseEventKind, x: u16, y: u16) {
    on_mouse(
        app,
        MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        },
    );
}

fn down(app: &mut App, x: u16, y: u16) {
    mouse(app, MouseEventKind::Down(MouseButton::Left), x, y);
}

fn drag(app: &mut App, x: u16, y: u16) {
    mouse(app, MouseEventKind::Drag(MouseButton::Left), x, y);
}

fn up(app: &mut App, x: u16, y: u16) {
    mouse(app, MouseEventKind::Up(MouseButton::Left), x, y);
}

fn areas(app: &App) -> Vec<Rect> {
    app.current_tab().unwrap().areas(AREA)
}

/// The row of the top pane's bottom edge: the root border, dragged here.
fn top_edge(app: &App) -> u16 {
    areas(app)[0].bottom() - 1
}

#[test]
fn a_click_in_a_pane_focuses_it() {
    let mut app = app();
    let target = areas(&app)[2];
    down(&mut app, target.x + 3, target.y + 3);
    assert_eq!(app.focused_pane, 2);
    assert_eq!(app.grab, None, "a click in a pane grabs nothing");
}

#[test]
fn dragging_a_border_follows_the_pointer_until_released() {
    let mut app = app();
    let edge = top_edge(&app);
    down(&mut app, 10, edge);
    for row in [20, 14, 30] {
        drag(&mut app, 40, row);
        assert!(
            top_edge(&app).abs_diff(row) <= 1,
            "edge at {} for {row}",
            top_edge(&app)
        );
    }
    up(&mut app, 40, 30);
    let before = app.layout.clone();
    drag(&mut app, 40, 12);
    assert_eq!(app.layout, before, "released: the drag is over");
    assert_eq!(app.focused_pane, 0, "dragging doesn't move focus");
}

#[test]
fn dragging_the_inner_border_resizes_the_bottom_panes() {
    let mut app = app();
    let [_, left, right] = areas(&app)[..] else {
        panic!("three panes")
    };
    down(&mut app, right.x, right.y + 5);
    drag(&mut app, 29, right.y + 5);
    let [_, left_now, right_now] = areas(&app)[..] else {
        panic!("three panes")
    };
    assert!((left_now.right() - 1).abs_diff(29) <= 1, "{left_now:?}");
    assert_eq!(left_now.height, left.height, "heights untouched");
    assert_eq!(right_now.right(), right.right());
}

#[test]
fn a_border_stops_short_of_hiding_a_pane() {
    let mut app = app();
    let edge = top_edge(&app);
    down(&mut app, 10, edge);
    drag(&mut app, 10, 0);
    assert!(areas(&app)[0].height >= 2, "{:?}", areas(&app)[0]);
    drag(&mut app, 10, 200);
    assert!(areas(&app)[1].height >= 2, "{:?}", areas(&app)[1]);
}

#[test]
fn no_drag_without_a_grab_or_across_tabs() {
    let mut app = app();
    let before = app.layout.clone();
    down(&mut app, 10, 10);
    drag(&mut app, 10, 30);
    assert_eq!(app.layout, before, "the press was inside a pane");

    let edge = top_edge(&app);
    down(&mut app, 10, edge);
    app.on_right();
    drag(&mut app, 10, 30);
    assert_eq!(app.layout, before, "the grab was on another tab");
    assert_eq!(app.grab, None);
}

#[test]
fn the_mouse_leaves_panes_alone_under_a_prompt_or_modal() {
    let mut app = app();
    let before = app.layout.clone();
    app.query_modal_open = true;
    let edge = top_edge(&app);
    down(&mut app, 10, edge);
    drag(&mut app, 10, 30);
    app.query_modal_open = false;
    app.on_key_code(crossterm::event::KeyCode::Char('w'));
    app.on_key_code(crossterm::event::KeyCode::Char('s'));
    let edge = top_edge(&app);
    down(&mut app, 10, edge);
    drag(&mut app, 10, 30);
    assert_eq!(app.layout, before);
    app.tabs.index = app.layout.tabs.len();
    app.mode = crate::layout_mode::Mode::Normal;
    down(&mut app, 10, 10);
    assert_eq!(app.grab, None, "the Queries tab has no borders");
}

/// Where `text` is drawn on the tab bar's row of `screen`, as a column.
fn column_of(screen: &str, text: &str) -> u16 {
    let line = screen.lines().nth(2).expect("the tab bar's row");
    let at = line
        .find(text)
        .unwrap_or_else(|| panic!("{text} not in {line}"));
    ratatui::text::Span::raw(&line[..at]).width() as u16
}

fn click(app: &mut App, x: u16, y: u16) {
    down(app, x, y);
    up(app, x, y);
}

/// Each title is clicked where it's actually drawn: the targets follow
/// ratatui's Tabs layout, or this fails.
#[test]
fn a_click_on_a_tab_title_goes_to_that_tab() {
    let mut app = app_with(&remote(), "default");
    let screen = crate::render_tests::draw(&mut app);
    let titles = app.tabs.titles.clone();
    assert!(titles.len() > 2, "{titles:?}");
    for (index, title) in titles.iter().enumerate().rev() {
        let x = column_of(&screen, title);
        app.focused_pane = 1;
        click(&mut app, x + 1, 2);
        assert_eq!(app.tabs.index, index, "clicked {title} at {x}");
        assert_eq!(app.focused_pane, 0, "as the arrow keys do");
        // Off the title's last column: the divider, not the next tab.
        click(
            &mut app,
            x + ratatui::text::Span::raw(title.as_str()).width() as u16 + 1,
            2,
        );
        assert_eq!(app.tabs.index, index, "the space after {title}");
    }
}

#[test]
fn the_tab_bars_hints_open_queries_and_help_and_quit_stays_a_key() {
    let mut app = app_with(&remote(), "default");
    let screen = crate::render_tests::draw(&mut app);
    click(&mut app, column_of(&screen, "[?] Help") + 2, 2);
    assert!(app.help_modal_open);
    app.help_modal_open = false;
    click(&mut app, column_of(&screen, "[q] Queries") + 2, 2);
    assert!(app.query_modal_open);
    app.query_modal_open = false;
    click(&mut app, column_of(&screen, "[Q/Esc] Quit") + 2, 2);
    assert!(!app.should_quit, "a stray click doesn't quit");
}

#[test]
fn the_wheel_over_a_pane_focuses_it_and_moves_its_selection() {
    let mut app = app_with(&remote(), "default");
    let pane = 1;
    let query = app.current_tab().unwrap().panes[pane].query;
    let fields = crate::catalog::field_metadata(query);
    let rows = (0..20).map(|i| vec![i.to_string(); fields.len()]).collect();
    app.query_results.insert(
        query,
        crate::query_system::QueryResult::success(rows, query.name().to_string(), fields.to_vec()),
    );
    crate::render_tests::draw(&mut app);
    let area = app.current_tab().unwrap().areas(app.pane_area)[pane];
    let (x, y) = (area.x + area.width / 2, area.y + area.height / 2);
    mouse(&mut app, MouseEventKind::ScrollDown, x, y);
    assert_eq!(app.focused_pane, pane);
    assert_eq!(app.selected_row.get(&pane), Some(&3));
    mouse(&mut app, MouseEventKind::ScrollDown, x, y);
    mouse(&mut app, MouseEventKind::ScrollUp, x, y);
    assert_eq!(app.selected_row.get(&pane), Some(&3));
    // Outside every pane: nothing moves.
    mouse(&mut app, MouseEventKind::ScrollDown, x, 0);
    assert_eq!(app.selected_row.get(&pane), Some(&3));
}
