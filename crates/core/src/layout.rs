//! Layouts: what the TUI shows, as tabs of panes. A tab is a tree of
//! two-way splits; each leaf is a pane showing one catalog query, named as
//! the catalog names it (`active_connections`). Saved as JSON in
//! `~/.config/neverlight-pgtop/layouts/<name>.json`, private like the config.
//!
//! ```json
//! {"tabs": [{"title": "Main", "root":
//!   {"rows": {"ratio": 60,
//!     "first": {"pane": {"query": "active_connections"}},
//!     "second": {"columns": {"ratio": 50,
//!       "first": {"pane": {"query": "lock_info"}},
//!       "second": {"pane": {"query": "database_sizes", "refresh_seconds": 30}}}}}}}]}
//! ```
//!
//! This module checks the shape (`Layout::check`); the frontend checks the
//! query names against its catalog. A layout that fails either is an error
//! at startup, never a pane quietly missing.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const LAYOUTS_DIR: &str = "layouts";

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub tabs: Vec<Tab>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Tab {
    pub title: String,
    pub root: Node,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Node {
    /// `first` above `second`.
    Rows(Split),
    /// `first` left of `second`.
    Columns(Split),
    Pane(Pane),
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Split {
    /// `first`'s share, in percent: 1 to 99.
    pub ratio: u16,
    pub first: Box<Node>,
    pub second: Box<Node>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Pane {
    /// The catalog query's name.
    pub query: String,
    /// Refresh this pane's query this often, instead of the remote's query
    /// interval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_seconds: Option<u32>,
}

impl Node {
    /// The panes, in order: first before second, depth first. Focus moves
    /// in this order, and a pane's index in it is its identity.
    pub fn panes(&self) -> Vec<&Pane> {
        match self {
            Node::Pane(pane) => vec![pane],
            Node::Rows(split) | Node::Columns(split) => {
                let mut panes = split.first.panes();
                panes.extend(split.second.panes());
                panes
            }
        }
    }

    fn check(&self, at: &str) -> Result<(), String> {
        match self {
            Node::Pane(pane) => match pane.refresh_seconds {
                Some(0) => Err(format!("{at}: refresh_seconds must be at least 1")),
                _ => Ok(()),
            },
            Node::Rows(split) | Node::Columns(split) => {
                if !(1..=99).contains(&split.ratio) {
                    return Err(format!("{at}: ratio {} is not 1 to 99", split.ratio));
                }
                split.first.check(&format!("{at}.first"))?;
                split.second.check(&format!("{at}.second"))
            }
        }
    }
}

impl Layout {
    /// Parse and check a layout's JSON.
    pub fn from_json(json: &str) -> Result<Layout, String> {
        let layout: Layout = serde_json::from_str(json).map_err(|e| e.to_string())?;
        layout.check()?;
        Ok(layout)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a layout always serializes")
    }

    /// At least one tab, each titled; ratios within 1 to 99; intervals at
    /// least a second. The error names where (`tabs[1].root.second`).
    pub fn check(&self) -> Result<(), String> {
        if self.tabs.is_empty() {
            return Err("no tabs".to_string());
        }
        for (i, tab) in self.tabs.iter().enumerate() {
            if tab.title.trim().is_empty() {
                return Err(format!("tabs[{i}]: no title"));
            }
            tab.root.check(&format!("tabs[{i}].root"))?;
        }
        Ok(())
    }
}

/// A layout name is a file name: letters, digits, `-` and `_` only, so it
/// can't reach outside the layouts directory.
pub fn check_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "layout name {name:?}: use letters, digits, - and _ only"
        ))
    }
}

/// The layouts directory, under neverlight-pgtop's config directory.
pub fn dir() -> io::Result<PathBuf> {
    Ok(crate::config::neverlight_pgtop_dir()?.join(LAYOUTS_DIR))
}

fn path_in(dir: &Path, name: &str) -> io::Result<PathBuf> {
    check_name(name).map_err(io::Error::other)?;
    Ok(dir.join(format!("{name}.json")))
}

/// The layout saved as `name` in `dir`, if there is one. One that doesn't
/// parse or check is an error naming the file.
pub fn load_from(dir: &Path, name: &str) -> io::Result<Option<Layout>> {
    let path = path_in(dir, name)?;
    if !path.exists() {
        return Ok(None);
    }
    let json = fs::read_to_string(&path)?;
    Layout::from_json(&json)
        .map(Some)
        .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))
}

/// Save `layout` as `name` in `dir`, private to its owner.
pub fn save_to(dir: &Path, name: &str, layout: &Layout) -> io::Result<()> {
    layout.check().map_err(io::Error::other)?;
    crate::config::write_private(&path_in(dir, name)?, &layout.to_json())
}

/// The layouts saved in `dir`, by name, sorted.
pub fn list_in(dir: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut names = Vec::new();
    for entry in entries {
        let path = entry?.path();
        let name = path
            .file_stem()
            .and_then(|n| n.to_str())
            .map(str::to_string);
        if let Some(name) = name
            && path.extension().is_some_and(|e| e == "json")
            && check_name(&name).is_ok()
        {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// Delete the layout saved as `name` in `dir`.
pub fn delete_in(dir: &Path, name: &str) -> io::Result<()> {
    fs::remove_file(path_in(dir, name)?)
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
