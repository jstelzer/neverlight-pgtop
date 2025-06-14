# TODO

I want a more visual way to see what's going on in pg in my terminal.

Add a way to visualize the following

* Show Table Bloats
* Locks
* Slow Queries (in flight, time spent?)

## Config

Down the road

* establish a config format
* add cli args to establish conns/add new ones
* add list all for config(s)

## tui

Migrate from `tui` to `ratatui`. It's much more interactive and has a lot more features.
https://ratatui.rs

## Mouse

Right now I just drive everything from the keyboard.

Mouse Support in Crossterm
Crossterm can capture mouse events such as clicks, scrolls, and movement. To enable and handle mouse events:

Enable Mouse Capture: You must enable mouse event capturing in your application.
Listen for Mouse Events: You can then listen for mouse events in your event loop, just like you do for keyboard events.
Example: Handling Mouse Events

```rust
use crossterm::{
    event::{self, EnableMouseCapture, DisableMouseCapture, Event, MouseEvent, MouseEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{stdout, Write};

fn main() -> crossterm::Result<()> {
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    loop {
        if event::poll(std::time::Duration::from_millis(500))? {
            match event::read()? {
                Event::Mouse(me) => match me.kind {
                    MouseEventKind::Down(button) => {
                        println!("Mouse button {:?} pressed at ({}, {})", button, me.column, me.row);
                    }
                    _ => {}
                }
                Event::Key(key_event) => {
                    // Handle keyboard events
                }
                _ => {}
            }
        }
    }

    // Don't forget to disable mouse capture and leave alternate screen when done!
    // execute!(stdout, LeaveAlternateScreen, DisableMouseCapture)?;
    // Ok(())
}
```

