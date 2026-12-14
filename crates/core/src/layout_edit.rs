//! Editing a layout (`crate::layout`): what the TUI's layout mode does to
//! the tree. Panes are named by their index in tree order, as the TUI
//! numbers them. An edit that can't apply (the last pane, the last tab, no
//! split to resize) is an error and leaves the layout as it was.

use crate::layout::{Layout, Node, Pane, Split, Tab};

/// Which way a split divides its area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// Stacked: heights change.
    Rows,
    /// Side by side: widths change.
    Columns,
}

/// A step from a split to one of its halves: a split's path from its tab's
/// root is the steps that reach it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    First,
    Second,
}

/// How far one resize moves a split, in percent of its area.
pub const RESIZE_STEP: u16 = 5;
/// No resize makes a pane smaller than this share of its split.
pub const MIN_SHARE: u16 = 5;

impl Node {
    fn pane_count(&self) -> usize {
        match self {
            Node::Pane(_) => 1,
            Node::Rows(split) | Node::Columns(split) => {
                split.first.pane_count() + split.second.pane_count()
            }
        }
    }

    /// The leaf for pane `index`.
    fn leaf_mut(&mut self, index: usize) -> Option<&mut Node> {
        match self {
            Node::Pane(_) => (index == 0).then_some(self),
            Node::Rows(split) | Node::Columns(split) => {
                let in_first = split.first.pane_count();
                if index < in_first {
                    split.first.leaf_mut(index)
                } else {
                    split.second.leaf_mut(index - in_first)
                }
            }
        }
    }

    /// Remove pane `index`: its sibling takes its parent's place. False if
    /// this node is the pane (nothing to put in its place) or has no such
    /// pane.
    fn remove(&mut self, index: usize) -> bool {
        let (Node::Rows(split) | Node::Columns(split)) = self else {
            return false;
        };
        let in_first = split.first.pane_count();
        let (target, sibling, index) = if index < in_first {
            (&mut split.first, &mut split.second, index)
        } else {
            (&mut split.second, &mut split.first, index - in_first)
        };
        if !matches!(**target, Node::Pane(_)) {
            return target.remove(index);
        }
        if index != 0 {
            return false;
        }
        let placeholder = Node::Pane(Pane {
            query: String::new(),
            refresh_seconds: None,
        });
        let kept = std::mem::replace(&mut **sibling, placeholder);
        *self = kept;
        true
    }

    /// Give pane `index` more (`grow`) or less of the nearest enclosing
    /// split along `axis`. False if there's no such split.
    fn resize(&mut self, index: usize, axis: Axis, grow: bool) -> bool {
        let here = match self {
            Node::Pane(_) => return false,
            Node::Rows(_) => Axis::Rows,
            Node::Columns(_) => Axis::Columns,
        };
        let (Node::Rows(split) | Node::Columns(split)) = self else {
            return false;
        };
        let in_first = split.first.pane_count();
        let inner = if index < in_first {
            split.first.resize(index, axis, grow)
        } else {
            split.second.resize(index - in_first, axis, grow)
        };
        if inner {
            return true;
        }
        if here != axis {
            return false;
        }
        // The ratio is first's share: growing a pane in second shrinks it.
        let more_first = grow == (index < in_first);
        split.ratio = if more_first {
            split.ratio.saturating_add(RESIZE_STEP)
        } else {
            split.ratio.saturating_sub(RESIZE_STEP)
        }
        .clamp(MIN_SHARE, 100 - MIN_SHARE);
        true
    }
}

impl Layout {
    fn tab_mut(&mut self, tab: usize) -> Result<&mut Tab, String> {
        self.tabs
            .get_mut(tab)
            .ok_or_else(|| format!("no tab {tab}"))
    }

    fn leaf(&mut self, tab: usize, pane: usize) -> Result<&mut Node, String> {
        self.tab_mut(tab)?
            .root
            .leaf_mut(pane)
            .ok_or_else(|| format!("no pane {pane}"))
    }

    /// Split pane `pane` in two along `axis`, half each: it keeps the first
    /// half, `new` takes the second. The new pane's index.
    pub fn split_pane(
        &mut self,
        tab: usize,
        pane: usize,
        axis: Axis,
        new: Pane,
    ) -> Result<usize, String> {
        let leaf = self.leaf(tab, pane)?;
        let placeholder = Node::Pane(Pane {
            query: String::new(),
            refresh_seconds: None,
        });
        let old = std::mem::replace(leaf, placeholder);
        let split = Split {
            ratio: 50,
            first: Box::new(old),
            second: Box::new(Node::Pane(new)),
        };
        *leaf = match axis {
            Axis::Rows => Node::Rows(split),
            Axis::Columns => Node::Columns(split),
        };
        Ok(pane + 1)
    }

    /// Remove pane `pane`; its sibling takes the space. Not a tab's last.
    pub fn remove_pane(&mut self, tab: usize, pane: usize) -> Result<(), String> {
        let root = &mut self.tab_mut(tab)?.root;
        if root.pane_count() == 1 {
            return Err("the tab's only pane: delete the tab instead".to_string());
        }
        if root.remove(pane) {
            Ok(())
        } else {
            Err(format!("no pane {pane}"))
        }
    }

    /// Keep only pane `pane` in its tab.
    pub fn only_pane(&mut self, tab: usize, pane: usize) -> Result<(), String> {
        let kept = self.leaf(tab, pane)?.clone();
        self.tab_mut(tab)?.root = kept;
        Ok(())
    }

    /// Make pane `pane` taller or shorter (`Axis::Rows`), wider or narrower
    /// (`Axis::Columns`), by moving the nearest split that way.
    pub fn resize_pane(
        &mut self,
        tab: usize,
        pane: usize,
        axis: Axis,
        grow: bool,
    ) -> Result<(), String> {
        let root = &mut self.tab_mut(tab)?.root;
        if pane >= root.pane_count() {
            return Err(format!("no pane {pane}"));
        }
        if root.resize(pane, axis, grow) {
            Ok(())
        } else {
            Err(match axis {
                Axis::Rows => "no pane above or below to trade height with",
                Axis::Columns => "no pane beside it to trade width with",
            }
            .to_string())
        }
    }

    /// Set the ratio of the split at `path` in tab `tab` (a dragged border),
    /// kept within `MIN_SHARE` of either end.
    pub fn set_ratio(&mut self, tab: usize, path: &[Side], ratio: u16) -> Result<(), String> {
        let mut node = &mut self.tab_mut(tab)?.root;
        for side in path {
            let (Node::Rows(split) | Node::Columns(split)) = node else {
                return Err("no split there".to_string());
            };
            node = match side {
                Side::First => &mut split.first,
                Side::Second => &mut split.second,
            };
        }
        let (Node::Rows(split) | Node::Columns(split)) = node else {
            return Err("no split there".to_string());
        };
        split.ratio = ratio.clamp(MIN_SHARE, 100 - MIN_SHARE);
        Ok(())
    }

    /// Add a tab after the others, one pane. Its index.
    pub fn add_tab(&mut self, title: &str, pane: Pane) -> Result<usize, String> {
        if title.trim().is_empty() {
            return Err("a tab needs a title".to_string());
        }
        self.tabs.push(Tab {
            title: title.trim().to_string(),
            root: Node::Pane(pane),
        });
        Ok(self.tabs.len() - 1)
    }

    /// Remove tab `tab`. Not the last one.
    pub fn remove_tab(&mut self, tab: usize) -> Result<(), String> {
        self.tab_mut(tab)?;
        if self.tabs.len() == 1 {
            return Err("the layout's only tab".to_string());
        }
        self.tabs.remove(tab);
        Ok(())
    }
}

#[cfg(test)]
#[path = "layout_edit_tests.rs"]
mod tests;
