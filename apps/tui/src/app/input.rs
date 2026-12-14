//! Keys in normal mode: tabs, panes, rows, sorting, search, the modals,
//! refresh timing and the rate view. Layout mode's keys are
//! `layout_mode.rs`'s; crossterm.rs routes between them.

use super::*;

// Macro for updating pane state
macro_rules! update_pane_state {
    ($self:expr, $pane:expr, $row:expr) => {
        $self.selected_row.insert($pane, $row);
        $self.table_scroll.insert($pane, $row);
    };
}

// Macro for navigation logic
macro_rules! handle_navigation {
    ($self:expr, $delta_fn:expr) => {
        if $self.on_queries_tab() {
            // Queries tab: one table, navigated as pane 0
            let len = $self.get_modal_query_result().map(|r| r.len()).unwrap_or(0);
            let current_row = *$self.selected_row.get(&0).unwrap_or(&0);
            let new_row = $delta_fn(current_row, len);
            update_pane_state!($self, 0, new_row);
        } else {
            // Multi-pane tabs
            let len = $self.focused_pane_rows_len();
            let current_row = *$self.selected_row.get(&$self.focused_pane).unwrap_or(&0);
            let new_row = $delta_fn(current_row, len);
            update_pane_state!($self, $self.focused_pane, new_row);
        }
    };
}

impl App<'_> {
    pub fn on_key_code(&mut self, code: KeyCode) {
        self.notice = None;

        if self.query_modal_open {
            let modal_queries = PredefinedQuery::modal_queries();
            match code {
                KeyCode::Char('j') | KeyCode::Down => {
                    if self.query_modal_index + 1 < modal_queries.len() {
                        self.query_modal_index += 1;
                    }
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    if self.query_modal_index > 0 {
                        self.query_modal_index -= 1;
                    }
                }
                KeyCode::Enter => {
                    let selected_query = modal_queries[self.query_modal_index];
                    self.query_modal_open = false;
                    self.tabs.index = self.layout.tabs.len();
                    self.reset_pane_scroll_states();
                    self.search_state.clear();
                    // Show it loading, not an old result; the scheduler
                    // runs it once the modal has closed (sync_wants).
                    self.query_results.remove(&selected_query);
                }
                KeyCode::Esc => {
                    self.query_modal_open = false;
                }
                _ => {}
            }
            return;
        }

        if self.search_state.mode {
            match code {
                KeyCode::Enter => {
                    self.search_state.mode = false;
                    // Implement search commit logic
                }
                KeyCode::Esc => {
                    self.search_state.clear();
                }
                KeyCode::Backspace => {
                    self.search_state.input.pop();
                }
                KeyCode::Char(c) => {
                    self.search_state.input.push(c);
                }
                _ => {}
            }
            return;
        }
        let enter = KeyCode::Char(self.keys.key(crate::keys::Action::EnterLayoutMode));
        if !self.mode.is_normal() || code == enter {
            return crate::layout_mode::on_key(self, code);
        }

        match code {
            KeyCode::Char('q') => {
                self.query_modal_open = true;
                self.query_modal_index = 0;
                self.reset_pane_scroll_states();
            }
            KeyCode::Char('Q') | KeyCode::Esc => {
                self.should_quit = true;
            }
            KeyCode::Char('/') => {
                self.search_state.mode = true;
                self.search_state.input.clear();
            }
            KeyCode::Down => {
                handle_navigation!(self, |current: usize, len: usize| {
                    if current + 1 < len {
                        current + 1
                    } else {
                        current
                    }
                });
            }
            KeyCode::Up => {
                handle_navigation!(self, |current: usize, _len: usize| {
                    current.saturating_sub(1)
                });
            }
            KeyCode::PageDown => {
                handle_navigation!(self, |current: usize, len: usize| {
                    (current.saturating_add(10)).min(len.saturating_sub(1))
                });
            }
            KeyCode::PageUp => {
                handle_navigation!(self, |current: usize, _len: usize| {
                    current.saturating_sub(10)
                });
            }
            KeyCode::Home => {
                handle_navigation!(self, |_current: usize, _len: usize| 0);
            }
            KeyCode::End => {
                handle_navigation!(self, |_current: usize, len: usize| {
                    if len > 0 { len - 1 } else { 0 }
                });
            }
            // Pane navigation
            KeyCode::Tab => {
                self.focus_next_pane();
            }
            KeyCode::BackTab => {
                self.focus_previous_pane();
            }
            KeyCode::Char('s') => {
                // Next sort column
                let result = if self.on_queries_tab() {
                    self.get_modal_query_result()
                } else {
                    self.get_focused_pane_result()
                };

                if let Some(result) = result {
                    let max_cols = result.field_metadata.len();
                    if max_cols > 0 {
                        self.sort_col = (self.sort_col + 1) % max_cols;
                    }
                }
            }
            KeyCode::Char('S') => self.sort_desc = !self.sort_desc,
            KeyCode::Char('r') => {
                let query = self.get_query_for_pane(self.focused_pane);
                self.notice = query.map(|q| self.rates.toggle(q));
            }
            KeyCode::Char('?') => {
                // Toggle help modal
                self.help_modal_open = !self.help_modal_open;
            }
            // Timing adjustment hotkeys
            KeyCode::Char('+') => {
                // Increase query refresh interval
                self.increase_query_refresh_interval();
            }
            KeyCode::Char('-') => {
                // Decrease query refresh interval
                self.decrease_query_refresh_interval();
            }
            KeyCode::Char('=') => {
                // Increase stats refresh interval
                self.increase_stats_refresh_interval();
            }
            KeyCode::Char('_') => {
                // Decrease stats refresh interval
                self.decrease_stats_refresh_interval();
            }
            _ => {}
        }
    }
}
