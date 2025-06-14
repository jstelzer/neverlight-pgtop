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
Integrating with TUI Libraries
If you are using a higher-level TUI library (like ratatui, formerly tui-rs), they also support mouse events and provide abstractions for handling them, including mapping clicks to widgets like tabs or column headers.

You would need to:
Enable mouse capture.
In your event loop, handle Event::Mouse and map the coordinates to your UI elements (tabs, headers, etc.).
Update your UI state accordingly.
Summary
Yes, crossterm supports mouse events. You can detect clicks and their positions.
You need to implement logic to map mouse coordinates to UI elements (tabs, headers, etc.).
If using a TUI library, check its documentation for more ergonomic mouse support.
If you want, I can show you how to add basic mouse support to your current event loop or help map mouse clicks to specific UI elements in your codebase. Would you like a concrete example for your app?

Feedback submitted
