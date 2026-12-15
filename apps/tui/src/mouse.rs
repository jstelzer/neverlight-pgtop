//! The mouse (#39), when the config's `mouse` turns it on: click a tab's
//! title to go to it, `[q] Queries` or `[?] Help` to open them; click a pane
//! to focus it, scroll over one to move its selection; drag the border
//! between two panes to resize them. A drag sets the split's ratio through
//! `neverlight_pgtop_core::layout_edit`, like layout mode's keys, within the same
//! bounds; nothing is saved until layout mode's save.

use crate::app::App;
use crate::layout::Border;
use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

/// The width a terminal gives `text`, as ratatui measures it.
fn width(text: &str) -> u16 {
    ratatui::text::Span::raw(text).width() as u16
}

/// The tab bar's key hints, after the titles.
pub const TAB_BAR_HINTS: &str = " [q] Queries [?] Help [Q/Esc] Quit";

/// Rows one wheel notch moves a pane's selection.
const WHEEL_ROWS: usize = 3;

/// What a click on the tab bar does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    Tab(usize),
    Queries,
    Help,
}

/// A clickable stretch of the tab bar: row `y`, columns `x..x_end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub y: u16,
    pub x: u16,
    pub x_end: u16,
    pub click: Click,
}

/// Where `ratatui::widgets::Tabs` draws each title inside its bordered
/// block in `area` (a space either side, `│` between), then the hints'
/// `[q] Queries` and `[?] Help`. `[Q/Esc] Quit` isn't clickable: a stray
/// click shouldn't end the session.
pub fn tab_bar_targets(area: Rect, titles: &[String]) -> Vec<Target> {
    let y = area.y + 1;
    let mut x = area.x + 1;
    let mut targets = Vec::new();
    let span = |x: u16, text: &str, click: Click| Target {
        y,
        x,
        x_end: x + width(text),
        click,
    };
    for (index, title) in titles.iter().enumerate() {
        x += 1;
        targets.push(span(x, title, Click::Tab(index)));
        x += width(title) + 2;
    }
    x += 1;
    for (word, click) in [("[q] Queries", Click::Queries), ("[?] Help", Click::Help)] {
        if let Some(at) = TAB_BAR_HINTS.find(word) {
            targets.push(span(x + width(&TAB_BAR_HINTS[..at]), word, click));
        }
    }
    targets
        .into_iter()
        .filter(|t| t.x_end <= area.x + area.width.saturating_sub(1))
        .collect()
}

/// The border being dragged, on the tab it was grabbed on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grab {
    tab: usize,
    border: Border,
}

pub fn on_mouse(app: &mut App, event: MouseEvent) {
    // A prompt, a list or a modal has the keyboard's attention: leave the
    // panes alone under it.
    let busy = app.query_modal_open || app.help_modal_open;
    let mode_ok = matches!(
        app.mode,
        crate::layout_mode::Mode::Normal | crate::layout_mode::Mode::Layout
    );
    if busy || !mode_ok {
        app.grab = None;
        return;
    }
    let (x, y) = (event.column, event.row);
    let normal = app.mode.is_normal();
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            if normal
                && let Some(target) = app
                    .tab_bar
                    .iter()
                    .find(|t| t.y == y && (t.x..t.x_end).contains(&x))
            {
                match target.click {
                    Click::Tab(index) => app.select_tab(index),
                    Click::Queries => app.on_key_code(KeyCode::Char('q')),
                    Click::Help => app.on_key_code(KeyCode::Char('?')),
                }
                return;
            }
            let Some(tab) = app.current_tab() else {
                return;
            };
            if let Some(border) = tab.border_at(app.pane_area, x, y) {
                app.grab = Some(Grab {
                    tab: app.tabs.index,
                    border,
                });
            } else if let Some(pane) = tab.pane_at(app.pane_area, x, y) {
                app.focused_pane = pane;
            }
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            let Some(grab) = app.grab.clone() else {
                return;
            };
            if grab.tab != app.tabs.index {
                app.grab = None;
                return;
            }
            let ratio = grab.border.ratio_at(x, y);
            let focus = app.focused_pane;
            crate::layout_mode::edit(app, |layout| {
                layout
                    .set_ratio(grab.tab, &grab.border.path, ratio)
                    .map(|()| focus)
            });
        }
        MouseEventKind::Up(MouseButton::Left) => app.grab = None,
        MouseEventKind::ScrollDown | MouseEventKind::ScrollUp if normal => {
            let over = match app.current_tab() {
                Some(tab) => tab.pane_at(app.pane_area, x, y),
                // The Queries tab: one table, anywhere in the pane area.
                None => contains(app.pane_area, x, y).then_some(0),
            };
            let Some(pane) = over else {
                return;
            };
            if app.current_tab().is_some() {
                app.focused_pane = pane;
            }
            let key = match event.kind {
                MouseEventKind::ScrollDown => KeyCode::Down,
                _ => KeyCode::Up,
            };
            for _ in 0..WHEEL_ROWS {
                app.on_key_code(key);
            }
        }
        _ => {}
    }
}

fn contains(area: Rect, x: u16, y: u16) -> bool {
    (area.x..area.x + area.width).contains(&x) && (area.y..area.y + area.height).contains(&y)
}

#[cfg(test)]
#[path = "mouse_tests.rs"]
mod tests;
