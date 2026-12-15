//! The layout the TUI shows (`neverlight_pgtop_core::layout`), with each pane's query
//! resolved against the catalog. Built-in layouts are JSON files compiled
//! in (`apps/tui/layouts/`), checked the same way as saved ones; a saved
//! layout with a built-in's name replaces it.

use crate::query_system::PredefinedQuery;
use neverlight_pgtop_core::layout::{self as saved, Node};
use neverlight_pgtop_core::layout_edit::Side;
use ratatui::layout::{Constraint, Direction, Layout as Split, Rect};
use std::path::Path;

/// The built-in layouts: `default` is the tabs neverlight-pgtop always had;
/// `minimal`, one pane on a long interval, for a server already in trouble.
pub const BUILT_IN: &[(&str, &str)] = &[
    ("default", include_str!("../layouts/default.json")),
    ("minimal", include_str!("../layouts/minimal.json")),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaneSpec {
    pub query: PredefinedQuery,
    /// Instead of the remote's query interval.
    pub refresh_seconds: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tree {
    Split {
        direction: Direction,
        ratio: u16,
        first: Box<Tree>,
        second: Box<Tree>,
    },
    /// The pane's index in its tab's `panes`.
    Pane(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub title: String,
    tree: Tree,
    /// In tree order: focus moves through them in this order.
    pub panes: Vec<PaneSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub tabs: Vec<Tab>,
    /// As saved: what layout mode edits and saves.
    pub source: saved::Layout,
}

/// Where a split's halves meet, for the mouse to drag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Border {
    /// The split's path from its tab's root.
    pub path: Vec<Side>,
    pub direction: Direction,
    /// The whole split.
    pub area: Rect,
    /// The two lines that meet: first's last and second's first (rows for
    /// stacked halves, columns for side-by-side ones).
    pub lines: (u16, u16),
}

impl Border {
    fn holds(&self, x: u16, y: u16) -> bool {
        let (along, across, start, end) = match self.direction {
            Direction::Vertical => (y, x, self.area.x, self.area.right()),
            Direction::Horizontal => (x, y, self.area.y, self.area.bottom()),
        };
        (along == self.lines.0 || along == self.lines.1) && (start..end).contains(&across)
    }

    /// The ratio that puts this border at `(x, y)`: first's share, to the
    /// line the pointer is on.
    pub fn ratio_at(&self, x: u16, y: u16) -> u16 {
        let (at, start, extent) = match self.direction {
            Direction::Vertical => (y, self.area.y, self.area.height),
            Direction::Horizontal => (x, self.area.x, self.area.width),
        };
        let first = u32::from(at.saturating_sub(start)) + 1;
        let extent = u32::from(extent.max(1));
        ((first * 100 + extent / 2) / extent).min(100) as u16
    }
}

impl Tab {
    /// Each pane's area within `area`, by pane index.
    pub fn areas(&self, area: Rect) -> Vec<Rect> {
        let mut areas = vec![Rect::default(); self.panes.len()];
        place(&self.tree, area, &mut areas);
        areas
    }

    /// Every split's border within `area`, a split before the ones inside it.
    pub fn borders(&self, area: Rect) -> Vec<Border> {
        let mut borders = Vec::new();
        collect_borders(&self.tree, area, &mut Vec::new(), &mut borders);
        borders
    }

    /// The innermost border at `(x, y)`, if any.
    pub fn border_at(&self, area: Rect, x: u16, y: u16) -> Option<Border> {
        self.borders(area).into_iter().rev().find(|b| b.holds(x, y))
    }

    pub fn pane_at(&self, area: Rect, x: u16, y: u16) -> Option<usize> {
        let point = ratatui::layout::Position::new(x, y);
        self.areas(area).iter().position(|a| a.contains(point))
    }
}

fn halves(direction: Direction, ratio: u16, area: Rect) -> (Rect, Rect) {
    let parts = Split::default()
        .direction(direction)
        .constraints([
            Constraint::Percentage(ratio),
            Constraint::Percentage(100 - ratio),
        ])
        .split(area);
    (parts[0], parts[1])
}

fn place(tree: &Tree, area: Rect, areas: &mut [Rect]) {
    match tree {
        Tree::Pane(i) => areas[*i] = area,
        Tree::Split {
            direction,
            ratio,
            first,
            second,
        } => {
            let (a, b) = halves(*direction, *ratio, area);
            place(first, a, areas);
            place(second, b, areas);
        }
    }
}

fn collect_borders(tree: &Tree, area: Rect, path: &mut Vec<Side>, out: &mut Vec<Border>) {
    let Tree::Split {
        direction,
        ratio,
        first,
        second,
    } = tree
    else {
        return;
    };
    let (a, b) = halves(*direction, *ratio, area);
    let lines = match direction {
        Direction::Vertical => (a.bottom().saturating_sub(1), b.y),
        Direction::Horizontal => (a.right().saturating_sub(1), b.x),
    };
    out.push(Border {
        path: path.clone(),
        direction: *direction,
        area,
        lines,
    });
    for (side, half, area) in [(Side::First, first, a), (Side::Second, second, b)] {
        path.push(side);
        collect_borders(half, area, path, out);
        path.pop();
    }
}

/// `node`'s tree, its panes appended to `panes` in tree order.
fn resolve_node(node: &Node, at: &str, panes: &mut Vec<PaneSpec>) -> Result<Tree, String> {
    let (direction, split) = match node {
        Node::Pane(pane) => {
            let Some(query) = PredefinedQuery::from_key(&pane.query) else {
                return Err(format!("{at}: no query named {:?}", pane.query));
            };
            panes.push(PaneSpec {
                query,
                refresh_seconds: pane.refresh_seconds,
            });
            return Ok(Tree::Pane(panes.len() - 1));
        }
        Node::Rows(split) => (Direction::Vertical, split),
        Node::Columns(split) => (Direction::Horizontal, split),
    };
    Ok(Tree::Split {
        direction,
        ratio: split.ratio,
        first: Box::new(resolve_node(&split.first, &format!("{at}.first"), panes)?),
        second: Box::new(resolve_node(&split.second, &format!("{at}.second"), panes)?),
    })
}

/// A checked layout's queries looked up in the catalog.
pub fn resolve(layout: &saved::Layout) -> Result<Layout, String> {
    let tabs = layout
        .tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let mut panes = Vec::new();
            let tree = resolve_node(&tab.root, &format!("tabs[{i}].root"), &mut panes)?;
            Ok(Tab {
                title: tab.title.clone(),
                tree,
                panes,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(Layout {
        tabs,
        source: layout.clone(),
    })
}

pub fn built_in(name: &str) -> Option<Result<Layout, String>> {
    let (_, json) = BUILT_IN.iter().find(|(n, _)| *n == name)?;
    Some(
        saved::Layout::from_json(json)
            .and_then(|layout| resolve(&layout))
            .map_err(|e| format!("built-in layout {name}: {e}")),
    )
}

/// The layout named `name`: saved in the layouts directory, else built in.
/// Anything wrong with it, or no such layout, is an error saying so.
pub fn load(name: &str) -> Result<Layout, String> {
    load_in(&saved::dir().map_err(|e| e.to_string())?, name)
}

/// `load`, from the layouts directory `dir`.
pub fn load_in(dir: &Path, name: &str) -> Result<Layout, String> {
    let Some(layout) = saved::load_from(dir, name).map_err(|e| e.to_string())? else {
        return built_in(name).unwrap_or_else(|| {
            let names: Vec<_> = BUILT_IN.iter().map(|(n, _)| *n).collect();
            Err(format!(
                "no layout {name:?}: not in {} and not built in ({})",
                dir.display(),
                names.join(", ")
            ))
        });
    };
    let file = dir.join(format!("{name}.json"));
    resolve(&layout).map_err(|e| format!("{}: {e}", file.display()))
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
