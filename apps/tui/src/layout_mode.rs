//! Layout mode (#38): edit the layout's tabs and panes, save and load
//! layouts, with plain keys (`crate::keys`) until Esc. Every edit goes
//! through `neverlight_pgtop_core::layout_edit` on the layout as saved, then is
//! resolved again; one that can't apply leaves the layout as it was and
//! says why.

use crate::app::App;
use crate::keys::{ACTIONS, Action};
use crate::layout::{BUILT_IN, load_in, resolve};
use crate::query_system::PredefinedQuery;
use crossterm::event::KeyCode;
use neverlight_pgtop_core::layout::{self as saved, Pane};
use neverlight_pgtop_core::layout_edit::Axis;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Normal,
    /// Keys are layout actions.
    Layout,
    /// The key list.
    Help,
    /// Typing a line.
    Prompt {
        purpose: Prompt,
        input: String,
    },
    /// Choosing from a list.
    Pick {
        purpose: Pick,
        items: Vec<String>,
        index: usize,
    },
    /// y deletes the saved layout `name`; any other key doesn't.
    ConfirmDelete {
        name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prompt {
    TabTitle,
    SaveAs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    /// The new pane's query, split from the focused pane.
    SplitQuery(Axis),
    /// The new tab's first query.
    TabQuery {
        title: String,
    },
    Load,
    Delete,
}

impl Mode {
    pub fn is_normal(&self) -> bool {
        *self == Mode::Normal
    }
}

pub fn on_key(app: &mut App, code: KeyCode) {
    let mode = std::mem::replace(&mut app.mode, Mode::Layout);
    app.mode = match mode {
        Mode::Normal => Mode::Layout,
        Mode::Layout => match code {
            KeyCode::Esc => Mode::Normal,
            KeyCode::Char(c) => match app.keys.action(c) {
                Some(action) => act(app, action),
                None => Mode::Layout,
            },
            _ => Mode::Layout,
        },
        Mode::Help => Mode::Layout,
        Mode::Prompt { purpose, input } => prompt_key(app, purpose, input, code),
        Mode::Pick {
            purpose,
            items,
            index,
        } => pick_key(app, purpose, items, index, code),
        Mode::ConfirmDelete { name } => {
            if code == KeyCode::Char('y') {
                match saved::delete_in(&app.layouts_dir, &name) {
                    Ok(()) => app.notice = Some(format!("deleted layout {name}")),
                    Err(e) => app.notice = Some(format!("{name}: {e}")),
                }
            }
            Mode::Layout
        }
    };
}

fn act(app: &mut App, action: Action) -> Mode {
    let pane_action = !matches!(
        action,
        Action::NewTab | Action::Save | Action::Load | Action::DeleteLayout | Action::Help
    );
    if pane_action && app.current_tab().is_none() {
        app.notice = Some("the Queries tab has no panes to change".to_string());
        return Mode::Layout;
    }
    let (tab, pane) = (app.tabs.index, app.focused_pane);
    match action {
        Action::EnterLayoutMode => {}
        Action::Help => return Mode::Help,
        Action::SplitBelow | Action::SplitRight => {
            let axis = match action {
                Action::SplitBelow => Axis::Rows,
                _ => Axis::Columns,
            };
            return pick_query(Pick::SplitQuery(axis));
        }
        Action::DeletePane => {
            edit(app, |l| l.remove_pane(tab, pane).map(|()| pane));
        }
        Action::OnlyPane => {
            edit(app, |l| l.only_pane(tab, pane).map(|()| 0));
        }
        Action::NextPane => app.focus_next_pane(),
        Action::PreviousPane => app.focus_previous_pane(),
        Action::Taller | Action::Shorter | Action::Wider | Action::Narrower => {
            let axis = match action {
                Action::Taller | Action::Shorter => Axis::Rows,
                _ => Axis::Columns,
            };
            let grow = matches!(action, Action::Taller | Action::Wider);
            edit(app, |l| l.resize_pane(tab, pane, axis, grow).map(|()| pane));
        }
        Action::NewTab => {
            return Mode::Prompt {
                purpose: Prompt::TabTitle,
                input: String::new(),
            };
        }
        Action::DeleteTab => {
            if edit(app, |l| l.remove_tab(tab).map(|()| 0)) {
                app.tabs.index = tab.saturating_sub(1);
            }
        }
        Action::Save => {
            return Mode::Prompt {
                purpose: Prompt::SaveAs,
                input: app.layout_name.clone(),
            };
        }
        Action::Load => {
            let mut names: Vec<String> = BUILT_IN.iter().map(|(n, _)| n.to_string()).collect();
            names.extend(saved::list_in(&app.layouts_dir).unwrap_or_default());
            names.sort();
            names.dedup();
            return pick(Pick::Load, names);
        }
        Action::DeleteLayout => {
            let names = saved::list_in(&app.layouts_dir).unwrap_or_default();
            if names.is_empty() {
                app.notice = Some("no saved layouts".to_string());
                return Mode::Layout;
            }
            return pick(Pick::Delete, names);
        }
    }
    Mode::Layout
}

/// Apply `change` to the layout as saved and show the result, focusing
/// the pane it returns. False, with a notice, if it didn't apply.
pub fn edit(
    app: &mut App,
    change: impl FnOnce(&mut saved::Layout) -> Result<usize, String>,
) -> bool {
    let mut source = app.layout.source.clone();
    let applied = change(&mut source).and_then(|focus| {
        source.check()?;
        Ok((resolve(&source)?, focus))
    });
    match applied {
        Ok((layout, focus)) => {
            app.set_layout(layout);
            app.focused_pane = focus.min(app.pane_count().saturating_sub(1));
            true
        }
        Err(e) => {
            app.notice = Some(e);
            false
        }
    }
}

fn pick(purpose: Pick, items: Vec<String>) -> Mode {
    Mode::Pick {
        purpose,
        items,
        index: 0,
    }
}

fn pick_query(purpose: Pick) -> Mode {
    let names = PredefinedQuery::ALL.iter().map(|q| q.name().to_string());
    pick(purpose, names.collect())
}

fn prompt_key(app: &mut App, purpose: Prompt, mut input: String, code: KeyCode) -> Mode {
    match code {
        KeyCode::Esc => return Mode::Layout,
        KeyCode::Backspace => {
            input.pop();
        }
        KeyCode::Char(c) => input.push(c),
        KeyCode::Enter => match purpose {
            Prompt::TabTitle if input.trim().is_empty() => {
                app.notice = Some("a tab needs a title".to_string());
            }
            Prompt::TabTitle => return pick_query(Pick::TabQuery { title: input }),
            Prompt::SaveAs => {
                let saved = saved::save_to(&app.layouts_dir, &input, &app.layout.source);
                app.notice = Some(match saved {
                    Ok(()) => {
                        app.layout_name = input.clone();
                        format!("saved layout {input}")
                    }
                    Err(e) => e.to_string(),
                });
                return Mode::Layout;
            }
        },
        _ => {}
    }
    Mode::Prompt { purpose, input }
}

fn pick_key(app: &mut App, purpose: Pick, items: Vec<String>, index: usize, code: KeyCode) -> Mode {
    let index = match code {
        KeyCode::Esc => return Mode::Layout,
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('n') => {
            (index + 1).min(items.len().saturating_sub(1))
        }
        KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('p') => index.saturating_sub(1),
        KeyCode::Enter => return chosen(app, purpose, &items[index]),
        _ => index,
    };
    Mode::Pick {
        purpose,
        items,
        index,
    }
}

fn chosen(app: &mut App, purpose: Pick, item: &str) -> Mode {
    let query = || {
        let query = PredefinedQuery::ALL.iter().find(|q| q.name() == item);
        Pane {
            query: query.map_or("", |q| q.key()).to_string(),
            refresh_seconds: None,
        }
    };
    let (tab, pane) = (app.tabs.index, app.focused_pane);
    match purpose {
        Pick::SplitQuery(axis) => {
            edit(app, |l| l.split_pane(tab, pane, axis, query()));
        }
        Pick::TabQuery { title } => {
            if edit(app, |l| l.add_tab(&title, query()).map(|_| 0)) {
                app.tabs.index = app.layout.tabs.len() - 1;
            }
        }
        Pick::Load => match load_in(&app.layouts_dir, item) {
            Ok(layout) => {
                app.set_layout(layout);
                app.layout_name = item.to_string();
                app.notice = Some(format!("loaded layout {item}"));
            }
            Err(e) => app.notice = Some(e),
        },
        Pick::Delete => {
            return Mode::ConfirmDelete {
                name: item.to_string(),
            };
        }
    }
    Mode::Layout
}

/// The mode's line at the bottom of the screen, and its list or key help.
pub fn draw(f: &mut Frame<'_>, app: &App) {
    let area = f.area();
    let line = match &app.mode {
        Mode::Normal => match &app.notice {
            Some(notice) => notice.clone(),
            None => return,
        },
        Mode::Layout | Mode::Help => {
            let help = app.keys.key(Action::Help);
            let notice = app.notice.as_deref().unwrap_or("");
            format!(
                "-- LAYOUT {} --  {help} keys, Esc done  {notice}",
                app.layout_name
            )
        }
        Mode::Prompt { purpose, input } => match purpose {
            Prompt::TabTitle => format!("New tab's title: {input}_"),
            Prompt::SaveAs => format!("Save layout as: {input}_"),
        },
        Mode::Pick { purpose, .. } => {
            let what = match purpose {
                Pick::SplitQuery(_) | Pick::TabQuery { .. } => "The new pane's query:",
                Pick::Load => "Load layout:",
                Pick::Delete => "Delete saved layout:",
            };
            format!("{what}  Enter choose, Esc back")
        }
        Mode::ConfirmDelete { name } => format!("Delete saved layout {name}? y/n"),
    };
    let bottom = Rect::new(area.x, area.bottom().saturating_sub(1), area.width, 1);
    let style = Style::default()
        .fg(Color::Black)
        .bg(Color::Yellow)
        .add_modifier(Modifier::BOLD);
    f.render_widget(Clear, bottom);
    f.render_widget(Paragraph::new(line).style(style), bottom);

    let lines: Vec<ListItem> = match &app.mode {
        Mode::Help => ACTIONS
            .iter()
            .skip(1)
            .map(|(action, _, _, what)| {
                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!(" {}  ", app.keys.key(*action)),
                        Style::default().fg(Color::Yellow),
                    ),
                    Span::raw(*what),
                ]))
            })
            .collect(),
        Mode::Pick { items, .. } => items.iter().map(|i| ListItem::new(i.as_str())).collect(),
        _ => return,
    };
    let height = (lines.len() as u16 + 2).min(area.height.saturating_sub(2));
    let width = 44.min(area.width);
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    let mut state = ListState::default();
    if let Mode::Pick { index, .. } = app.mode {
        state.select(Some(index));
    }
    let list = List::new(lines)
        .block(Block::default().borders(Borders::ALL).title("Layout"))
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(Clear, popup);
    f.render_stateful_widget(list, popup, &mut state);
}

#[cfg(test)]
#[path = "layout_mode_tests.rs"]
mod tests;
