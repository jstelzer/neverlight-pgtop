//! The layout the TUI shows (`pgtop_core::layout`), with each pane's query
//! resolved against the catalog. Built-in layouts are JSON files compiled
//! in (`apps/tui/layouts/`), checked the same way as saved ones; a saved
//! layout with a built-in's name replaces it.

use crate::query_system::PredefinedQuery;
use pgtop_core::layout::{self as saved, Node};
use ratatui::layout::{Constraint, Direction, Layout as Split, Rect};
use std::path::Path;

/// The built-in layouts: `default` is the tabs pgtop always had;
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

impl Tab {
    /// Each pane's area within `area`, by pane index.
    pub fn areas(&self, area: Rect) -> Vec<Rect> {
        let mut areas = vec![Rect::default(); self.panes.len()];
        place(&self.tree, area, &mut areas);
        areas
    }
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
            let parts = Split::default()
                .direction(*direction)
                .constraints([
                    Constraint::Percentage(*ratio),
                    Constraint::Percentage(100 - *ratio),
                ])
                .split(area);
            place(first, parts[0], areas);
            place(second, parts[1], areas);
        }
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
