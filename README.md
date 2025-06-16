# TODO

I want a more visual way to see what's going on in pg in my terminal.



## Config


I'm doing this before going much further with tabs.
I want to remove the need for .env/.envrc files as much as possible.

* establish a config format. Serialized json should be ok. 
* make sure secrets get persisted in a secure way.
* add cli args to establish  remotes. Rip off inspiration from git.
* add list all for config(s)

Usage examples
```bash
pgtop remote add mydb
pgtop remote list
pgtop remote remove mydb
pgtop monitor mydb
```

Those commands should drop you into a modal that allows you to fill out the details.
If you choose to save your password, the backend should put it in a secure location using the `keyring` crate.

The backend logic for generating the config should be in `remote.rs`.
The cli parsing should be in `main.rs`.

The location of the config file will be in `~/.config/pgtop/config.json` on linux. On macos the crate I'm using to resolve the path does the right thing and you end up with `~/Library/Application Support/pgtop/config.json`.

With the assumption that for now the only secret will be the password, and it will do something  like this:

```rust
    let entry = Entry::new("my-service", "my-name")?;
    entry.set_password("topS3cr3tP4$$w0rd")?
```

The format of the file will look like this:

```json
{
    "remotes": [
        {
            "name": "mydb",
            "host": "localhost",
            "port": 5432,
            "user": "postgres",
            "password": {
                "backend": "keyring",
                "keyring_service": "pgtop",
                "keyring_name": "mydb"
            }
            "database": "postgres"
        },
        {
            "name": "prod",
            "host": "prod.example.com",
            "port": 5432,
            "user": "postgres",
            "password": {
                "backend": "keyring",
                "keyring_service": "pgtop",
                "keyring_name": "prod"
            }
            "database": "postgres"
        }
    ]
}
```

If we really want to store passwords in plain text, we could do something like this:

```json
{
    "remotes": [
        {
            "name": "mydb",
            "host": "localhost",
            "port": 5432,
            "user": "postgres",
            "password": {
                "backend": "plaintext",
                "value": "topS3cr3tP4$$w0rd"
            }
            "database": "postgres"
        }
    ]
}
```
I refuse to do this (plaintext) for now on the basis that it's not secure.

For now, there's  no default. Connect explicitely to avoid confusion and be clear about what you're connecting to.

For now, quit and restart to connect to a different remote.

## Keyring

The first time you connect to a backend that requires a keyring, you will be prompted for your password.
This prompt ensures your password is never exposed in your shell history, environment variables, or process list.
Once entered, the password will be securely stored in your system keyring and used automatically in future sessions.

For now, the prompt is simple and occurs in the terminal.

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

## Tabs

This is all coming later now that I got the framework operational.

**Legend:**
- 🧠 = Performance/Analysis
- 📊 = Monitoring/Stats
- 🔸 = Issue/Alert
- 🔹 = Stat/Metric

---

🧠 1. Performance
- 🔸 **Long-running queries** — Identify and terminate problematic queries.
- 🔸 **Slow transactions** — See which sessions are holding up the system.
- 🔸 **High I/O / sequential scans** — Surface tables doing heavy sequential scans.
- 🔸 **Temp file usage** — Spot queries causing excessive temp file creation.

📊 2. Monitoring
- 🔹 **Active connections** — View all current client connections.
- 🔹 **IDLE in transaction** — Find sessions that are idle in transaction (potentially holding locks).
- 🔹 **Table bloat** — Estimate and display tables with significant bloat.

---

### Future Tabs & Ideas

⚙️ 3. Settings / Runtime
- 🔹 Config check (e.g. SHOW ALL)
- 🔹 Autovacuum stats

🔒 4. Locks / Blocking
- 🔹 Blocking chains
- 🔹 Lock contention analysis

🔄 5. Replication
- 🔹 Streaming replication status
- 🔹 Lag metrics

🧩 6. Extensions
- 🔹 pg_stat_statements integration
- 🔹 Other useful Postgres extensions

---

Migrate to https://github.com/cornucopia-rs/cornucopia .... unmaintained. Active fork https://github.com/halcyonnouveau/clorinde

Diesel isnt really buying me much. Most all of the queries i need are using raw sql on views in the postgres catalog.
Bonus: I get async for queries and _generated_ types for the results.

**User Stories:**
- Quickly identify queries that are causing high I/O.
- Spot idle transactions that might be holding locks.
- See which tables are suffering from bloat or inefficient queries.
- Surface configuration or runtime issues at a glance.

As the app evolves, each tab will offer both summary and detail views, with keyboard shortcuts for fast navigation.

🔹 Lock contention

🔒 3. Locking
🔹 Blocked vs blocking PIDs

🔹 Lock wait time

🔹 Deadlocks (if detectable)

🗄 4. Storage
🔹 Per-db and per-table size

🔹 Index bloat

🔹 TOAST usage

🧪 5. Query Experiments / Playground
🔹 Raw SQL REPL

🔹 Config check (e.g. SHOW ALL)

🔹 EXPLAIN planner interface? https://explain.depesz.com/ is probably better at what this than i am.

⚙️ 6. Settings / Runtime
🔹 Autovacuum stats

🔹 Background writer stats

🔹 Checkpoints, WAL stats

