//! Layout mode's keys (#38): one plain key enters it, plain keys act until
//! Esc. Emacs-flavored defaults (C-x 2, C-x 3, C-x 0, C-x 1, C-x o, C-x ^,
//! C-x }), without the prefix: Ctrl keys belong to the editor neverlight-pgtop may run
//! inside. Each can be rebound in the config's `layout_keys`.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    EnterLayoutMode,
    SplitBelow,
    SplitRight,
    DeletePane,
    OnlyPane,
    NextPane,
    PreviousPane,
    Taller,
    Shorter,
    Wider,
    Narrower,
    NewTab,
    DeleteTab,
    Save,
    Load,
    DeleteLayout,
    Help,
}

/// Every action: its config name, default key and what it does.
pub const ACTIONS: &[(Action, &str, char, &str)] = &[
    (
        Action::EnterLayoutMode,
        "enter_layout_mode",
        'w',
        "layout mode (from the tabs)",
    ),
    (
        Action::SplitBelow,
        "split_below",
        '2',
        "split the pane, new one below",
    ),
    (
        Action::SplitRight,
        "split_right",
        '3',
        "split the pane, new one right",
    ),
    (Action::DeletePane, "delete_pane", '0', "delete the pane"),
    (
        Action::OnlyPane,
        "only_pane",
        '1',
        "delete the tab's other panes",
    ),
    (Action::NextPane, "next_pane", 'o', "next pane"),
    (Action::PreviousPane, "previous_pane", 'O', "previous pane"),
    (Action::Taller, "taller", '^', "taller"),
    (Action::Shorter, "shorter", 'v', "shorter"),
    (Action::Wider, "wider", '}', "wider"),
    (Action::Narrower, "narrower", '{', "narrower"),
    (Action::NewTab, "new_tab", 't', "new tab"),
    (Action::DeleteTab, "delete_tab", 'T', "delete the tab"),
    (Action::Save, "save", 's', "save the layout"),
    (Action::Load, "load", 'l', "load a layout"),
    (
        Action::DeleteLayout,
        "delete_layout",
        'd',
        "delete a saved layout",
    ),
    (Action::Help, "help", '?', "these keys"),
];

/// Keys the tabs already use: entering layout mode can't take one.
pub const TAB_KEYS: &[char] = &['q', 'Q', '/', 's', 'S', 'r', '?', '+', '-', '=', '_'];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutKeys {
    keys: BTreeMap<Action, char>,
}

impl Default for LayoutKeys {
    fn default() -> Self {
        LayoutKeys {
            keys: ACTIONS.iter().map(|(a, _, k, _)| (*a, *k)).collect(),
        }
    }
}

impl LayoutKeys {
    /// The defaults with `overrides` (action name to key) applied. An
    /// unknown action, a key that isn't one character, two actions on one
    /// key in layout mode, or a tab key to enter it is an error.
    pub fn from_config(overrides: &BTreeMap<String, String>) -> Result<LayoutKeys, String> {
        let mut layout_keys = LayoutKeys::default();
        for (name, key) in overrides {
            let Some((action, ..)) = ACTIONS.iter().find(|(_, n, ..)| n == name) else {
                let names: Vec<_> = ACTIONS.iter().map(|(_, n, ..)| *n).collect();
                return Err(format!(
                    "layout_keys: no action {name:?} (there are {})",
                    names.join(", ")
                ));
            };
            let mut chars = key.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else {
                return Err(format!("layout_keys.{name}: {key:?} is not one key"));
            };
            layout_keys.keys.insert(*action, c);
        }
        let enter = layout_keys.key(Action::EnterLayoutMode);
        if TAB_KEYS.contains(&enter) {
            return Err(format!(
                "layout_keys.enter_layout_mode: {enter:?} is already a tab key"
            ));
        }
        let mut seen = BTreeMap::new();
        for (action, name, ..) in ACTIONS.iter().skip(1) {
            if let Some(other) = seen.insert(layout_keys.key(*action), name) {
                return Err(format!(
                    "layout_keys: {other} and {name} are both {:?}",
                    layout_keys.key(*action)
                ));
            }
        }
        Ok(layout_keys)
    }

    pub fn key(&self, action: Action) -> char {
        self.keys[&action]
    }

    /// The layout-mode action on `key`, if any.
    pub fn action(&self, key: char) -> Option<Action> {
        ACTIONS
            .iter()
            .skip(1)
            .map(|(a, ..)| *a)
            .find(|a| self.key(*a) == key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(a, k)| (a.to_string(), k.to_string()))
            .collect()
    }

    #[test]
    fn the_defaults_are_valid_and_distinct() {
        assert_eq!(
            LayoutKeys::from_config(&config(&[])),
            Ok(LayoutKeys::default())
        );
        let keys = LayoutKeys::default();
        for (action, ..) in ACTIONS.iter().skip(1) {
            assert_eq!(keys.action(keys.key(*action)), Some(*action));
        }
        assert_eq!(keys.key(Action::EnterLayoutMode), 'w');
    }

    #[test]
    fn a_key_can_be_rebound() {
        let keys =
            LayoutKeys::from_config(&config(&[("split_below", "-"), ("enter_layout_mode", "L")]))
                .expect("valid");
        assert_eq!(keys.action('-'), Some(Action::SplitBelow));
        assert_eq!(keys.action('2'), None);
        assert_eq!(keys.key(Action::EnterLayoutMode), 'L');
    }

    #[test]
    fn bad_bindings_are_errors() {
        for (pairs, expect) in [
            (&[("splitt_below", "x")][..], "no action \"splitt_below\""),
            (&[("taller", "^^")][..], "is not one key"),
            (&[("taller", "")][..], "is not one key"),
            (&[("taller", "v")][..], "both 'v'"),
            (&[("enter_layout_mode", "q")][..], "already a tab key"),
        ] {
            let error = LayoutKeys::from_config(&config(pairs)).unwrap_err();
            assert!(error.contains(expect), "{pairs:?}: {error}");
        }
    }
}
