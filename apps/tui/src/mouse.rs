//! The mouse (#39), when the config's `mouse` turns it on: click a pane to
//! focus it, drag the border between two panes to resize them. A drag sets
//! the split's ratio through `pgtop_core::layout_edit`, like layout mode's
//! keys, within the same bounds; nothing is saved until layout mode's save.

use crate::app::App;
use crate::layout::Border;
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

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
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) => {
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
        _ => {}
    }
}

#[cfg(test)]
#[path = "mouse_tests.rs"]
mod tests;
