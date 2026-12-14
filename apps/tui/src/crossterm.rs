use crate::{app::App, ui};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};

pub async fn run<'a>(app: &mut App<'a>, tick_rate: Duration) -> Result<(), Box<dyn Error>> {
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // run app
    let res = run_app(&mut terminal, app, tick_rate).await;

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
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
    let mut last_tick = Instant::now();
    // Trigger an initial background fetch immediately
    app.maybe_start_fetch();
    loop {
        // Apply any completed background updates before drawing
        app.poll_updates();
        terminal.draw(|f| ui::draw(f, app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));
        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Left => app.on_left(),
                    KeyCode::Right => app.on_right(),
                    _ => app.on_key_code(key.code),
                }
            }
        }
        if last_tick.elapsed() >= tick_rate {
            app.on_tick();
            // Non-blocking: on_tick may schedule a fetch, but we don't await it here
            last_tick = Instant::now();
        }
        if app.should_quit {
            return Ok(());
        }
    }
}
