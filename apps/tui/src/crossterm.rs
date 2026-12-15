use crate::{app::App, ui};
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyModifiers,
    },
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::{Backend, CrosstermBackend},
};
use std::{error::Error, io, time::Duration};

/// Run the UI. With `mouse`, capture the mouse (`crate::mouse`); without
/// it the terminal keeps it, so selecting text works as usual.
pub async fn run<'a>(
    app: &mut App<'a>,
    tick_rate: Duration,
    mouse: bool,
) -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    enter(&mut stdout, mouse)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // run app
    let res = run_app(&mut terminal, app, tick_rate).await;

    // restore terminal
    disable_raw_mode()?;
    if mouse {
        execute!(terminal.backend_mut(), DisableMouseCapture)?;
    }
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

async fn run_app<'a, B: Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App<'a>,
    tick_rate: Duration,
) -> io::Result<()>
where
    io::Error: From<B::Error>,
{
    loop {
        // The scheduler starts and collects runs; apply what's arrived.
        app.poll_updates();
        terminal.draw(|f| ui::draw(f, app))?;

        if crossterm::event::poll(tick_rate)? {
            handle(app, event::read()?);
        }
        if app.should_quit {
            return Ok(());
        }
    }
}

/// The alternate screen, and the mouse only if the config asks: capturing
/// it takes text selection away from the terminal.
fn enter(out: &mut impl io::Write, mouse: bool) -> io::Result<()> {
    execute!(out, EnterAlternateScreen)?;
    if mouse {
        execute!(out, EnableMouseCapture)?;
    }
    Ok(())
}

fn handle(app: &mut App, event: Event) {
    match event {
        Event::Key(key) => match route(key, app.mode.is_normal()) {
            Route::Ignore => {}
            Route::PreviousTab => app.on_left(),
            Route::NextTab => app.on_right(),
            Route::Key(code) => app.on_key_code(code),
        },
        Event::Mouse(mouse) => crate::mouse::on_mouse(app, mouse),
        _ => {}
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Route {
    Ignore,
    PreviousTab,
    NextTab,
    Key(KeyCode),
}

/// Where a key goes. Ctrl and Alt chords are the editor's or the
/// terminal's, never neverlight-pgtop's: dropping the modifier would turn C-w into w
/// and C-h into h. The arrows switch tabs only outside layout mode, whose
/// prompts and lists have keys of their own.
fn route(key: KeyEvent, normal_mode: bool) -> Route {
    if key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
    {
        return Route::Ignore;
    }
    match key.code {
        KeyCode::Left if normal_mode => Route::PreviousTab,
        KeyCode::Right if normal_mode => Route::NextTab,
        code => Route::Key(code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn ctrl_and_alt_chords_are_not_ours() {
        for modifiers in [KeyModifiers::CONTROL, KeyModifiers::ALT] {
            for c in ['w', 'h', 'q', 'Q'] {
                assert_eq!(route(key(KeyCode::Char(c), modifiers), true), Route::Ignore);
            }
        }
        let shifted = key(KeyCode::Char('O'), KeyModifiers::SHIFT);
        assert_eq!(route(shifted, false), Route::Key(KeyCode::Char('O')));
    }

    #[test]
    fn the_mouse_is_captured_only_when_asked() {
        // Any of the capture modes (1000 clicks, 1002 drags, 1003 all,
        // 1006 SGR) is what stops the terminal selecting text.
        let captures = |mouse| {
            let mut out = Vec::new();
            enter(&mut out, mouse).expect("written");
            let out = String::from_utf8(out).expect("text");
            assert!(out.contains("\x1b[?1049h"), "alternate screen: {out:?}");
            ["1000", "1002", "1003", "1006"]
                .iter()
                .any(|mode| out.contains(&format!("\x1b[?{mode}h")))
        };
        assert!(!captures(false));
        assert!(captures(true));
    }

    #[test]
    fn mouse_events_reach_the_panes() {
        use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
        let mut app = crate::render_tests::app_with(&crate::render_tests::remote(), "default");
        app.pane_area = ratatui::layout::Rect::new(0, 4, 100, 40);
        let click = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 95,
            row: 40,
            modifiers: KeyModifiers::NONE,
        };
        handle(&mut app, Event::Mouse(click));
        assert_eq!(app.focused_pane, 2);
        handle(
            &mut app,
            Event::Key(key(KeyCode::Right, KeyModifiers::NONE)),
        );
        assert_eq!(app.tabs.index, 1);
    }

    #[test]
    fn arrows_switch_tabs_only_outside_layout_mode() {
        let none = KeyModifiers::NONE;
        assert_eq!(route(key(KeyCode::Left, none), true), Route::PreviousTab);
        assert_eq!(route(key(KeyCode::Right, none), true), Route::NextTab);
        assert_eq!(
            route(key(KeyCode::Left, none), false),
            Route::Key(KeyCode::Left)
        );
        assert_eq!(
            route(key(KeyCode::Backspace, none), false),
            Route::Key(KeyCode::Backspace)
        );
    }
}
