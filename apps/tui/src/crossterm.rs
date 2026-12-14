use crate::{app::App, ui};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::{Backend, CrosstermBackend},
};
use std::{error::Error, io, time::Duration};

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
    loop {
        // The scheduler starts and collects runs; apply what's arrived.
        app.poll_updates();
        terminal.draw(|f| ui::draw(f, app))?;

        if crossterm::event::poll(tick_rate)?
            && let Event::Key(key) = event::read()?
        {
            match key.code {
                KeyCode::Left => app.on_left(),
                KeyCode::Right => app.on_right(),
                _ => app.on_key_code(key.code),
            }
        }
        if app.should_quit {
            return Ok(());
        }
    }
}
