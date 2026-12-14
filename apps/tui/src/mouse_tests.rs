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
