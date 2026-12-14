## Features

### Multi-Pane Dashboard
- **Main Tab**: Active Connections | Lock Info + Database Sizes
- **Activity Tab**: Slow Queries | Long Transactions + Idle Transactions  
- **Stats Tab**: High I/O Tables | Checkpoint Stats + Autovacuum Stats
- **Health Tab**: Wraparound Risk | Replication Slots + Xmin Horizon Holders
- **Queries Tab**: Specialized analysis queries (Table Bloat, Index Bloat, etc.)

### Real-Time Summary Bar

The top summary bar provides live database metrics updated every 15 seconds:

```
postgres@localhost:5432/mydb | PG 16.1 | TPS: 2.5 | RPS: 150.2 | Cache: 99.2% | Q:5s S:15s ⟳2s
```

#### Key Metrics Explained:

**TPS (Transactions Per Second)**
- **Source**: `xact_commit + xact_rollback` from `pg_stat_database`
- **Meaning**: Database transactions (both committed and rolled back) per second
- **Use**: Indicates overall transactional load and write activity
- **Example**: `TPS: 2.5` = 2.5 transactions/second

**RPS (Rows Per Second)**  
- **Source**: `tup_returned` from `pg_stat_database`
- **Meaning**: Rows/tuples returned per second from SELECT queries
- **Use**: Indicates read activity and data retrieval volume
- **Example**: `RPS: 150.2` = 150 rows/second returned

**Cache Hit Ratio**
- **Source**: `blks_hit / (blks_hit + blks_read)` from `pg_stat_database`
- **Meaning**: Percentage of reads served from memory vs disk
- **Use**: Higher is better (>95% is excellent)
- **Color**: Green (>95%), Yellow (>85%), Red (<85%)

**Timing Display**
- **Q:5s** = Query refresh interval (5 seconds)
- **S:15s** = Stats refresh interval (15 seconds) 
- **⟳2s** = Countdown to next stats refresh

> **Note**: TPS and RPS represent averaged rates over the last hour (or since stats reset), not instantaneous values.

## Navigation

### Multi-Pane Navigation
- `←` `→` - Switch between tabs
- `Tab` / `Shift+Tab` - Focus next/previous pane (Main/Activity/Stats tabs only)
- `↑` `↓` - Navigate rows in focused pane
- `PageUp` / `PageDown` - Jump 10 rows
- `Home` / `End` - Go to first/last row

### Query Management
- `q` - Open specialized query selector modal
- `s` - Cycle through sort columns
- `S` - Toggle sort direction (ascending/descending)

### Timing Controls
- `+` / `-` - Adjust query refresh interval (±1 second)
- `=` / `_` - Adjust stats refresh interval (±1 second)

### Other
- `?` - Show help
- `/` - Search within focused pane
- `Q` / `Esc` - Quit pgtop

## Installation

```bash
git clone https://github.com/jstelzer/pgtop.git
cd pgtop
cargo build --release --locked -p pgtop

./target/release/pgtop monitor mydb
```

Release binaries (Linux glibc/musl, macOS universal) are on the GitHub
releases page, with build provenance: `gh attestation verify FILE -R jstelzer/pgtop`.

## Configuration

### Remote Setup
```bash
# Add a database connection. On first connect pgtop asks for the password
# and keeps it in the system keyring; PGPASSWORD, if set, wins.
pgtop remote add mydb --host db.example.com --port 5432 --user foo --database whatever

# TLS: --sslmode disable | prefer (default) | require | verify-full.
# Only verify-full checks the server's certificate; --root-cert trusts a
# CA bundle (an RDS one, say) instead of the OS store.
pgtop remote add prod --host prod.example.com --sslmode verify-full --root-cert ~/certs/rds.pem

pgtop remote list
pgtop remote remove mydb
pgtop monitor mydb
```

### What pgtop does to the server

Every session pgtop opens is read-only, with `statement_timeout` 10 s,
`lock_timeout` 1 s and `idle_in_transaction_session_timeout` 10 s, shows in
`pg_stat_activity` as `application_name = pgtop`, and there are at most 4.
pgtop checks the server applied them before it starts, and won't run if it
didn't (a connection pooler dropping startup options, say). Each remote's
`limits` in the config file can change them. For a hard guarantee, connect
as a role that can't write, such as one granted only `pg_monitor`.

### Passwords and config
Passwords live in the system keyring (Keychain on macOS, the Secret Service
on Linux) or come from `PGPASSWORD`; never in the config file.

The config file is private to you (directory 0700, file 0600):
- `~/.config/pgtop/config.json` on Linux and macOS (`$XDG_CONFIG_HOME/pgtop/config.json` if that is set)

## Query Tabs

### Main Tab
- **Active Connections** (top): Current client connections and their status
- **Lock Info** (bottom left): Current locks and blocking queries
- **Database Sizes** (bottom right): Size breakdown by database

### Activity Tab  
- **Slow Queries** (top): Currently running queries sorted by duration
- **Long Running Transactions** (bottom left): Transactions with old backend_xmin
- **Idle in Transaction** (bottom right): Sessions idle in transaction (lock risk)

### Stats Tab
- **High I/O Tables** (top): Tables with most sequential scans and operations
- **Checkpoint Stats** (bottom left): Checkpoint and background writer metrics
- **Autovacuum Stats** (bottom right): Active autovacuum operations

### Health Tab
The outage risks, without having to ask:
- **Wraparound Risk** (top): transaction ID and multixact age per database
  and for this database's oldest tables, as a share of
  `autovacuum_freeze_max_age` and of the ~2³¹ hard stop
- **Replication Slots** (bottom left): every slot, active or not, and the WAL
  it keeps (an inactive slot fills the disk)
- **Xmin Horizon Holders** (bottom right): what stops vacuum removing dead
  rows, oldest first: snapshots held by backends, slots, prepared
  transactions, standbys with `hot_standby_feedback`

### Queries Tab
Specialized analysis queries accessed via modal:
- **Table Bloat**: Estimated table bloat analysis
- **Index Bloat**: Index size and bloat estimates  
- **Toast Usage**: TOAST table statistics
- **Temp File Usage**: Queries generating temporary files
- **Config Check**: PostgreSQL configuration review
- **Schema by Size**: Database schema size breakdown
- **Blocking Chains**: who waits on whom, from `pg_blocking_pids()`, including
  the queue behind waiting DDL
- **Largest Tables** / **Largest Indexes**
- **Prepared Transactions**: two-phase transactions never committed or
  rolled back (they hold locks and the xmin horizon across restarts)
- **Wait Events**: what active backends are waiting on right now
- **Connection Headroom**: client connections against `max_connections`
  less the reserved slots, by state and by top user, application and client
- **Top Statements**: from `pg_stat_statements`, the top five by total time,
  mean time, calls, blocks read and temp blocks written; says so if the
  extension isn't installed or preloaded
- **Replication Lag**: each standby's unsent, unflushed and unreplayed bytes
  and its write/flush/replay lag
- **WAL Archiver**: whether `archive_command` is failing, and how many
  segments wait to be archived
- **Database Counters**: per database, checksum failures, deadlocks, recovery
  conflicts, killed and fatal sessions, rollback ratio
- **Maintenance Progress**: VACUUM, ANALYZE, CREATE INDEX, CLUSTER, base
  backups and COPY running now, with phase and percent done

## Requirements

- PostgreSQL 17+ (some features require newer versions)
- Read access to `pg_stat_*` views
- Terminal with color support

## Development

Requires [rustup](https://rustup.rs), [mise](https://mise.jdx.dev) and Docker.

```bash
mise install   # just, jq, cargo-deny, cornucopia: pinned in mise.lock
just all       # what CI runs
```

`rust-toolchain.toml` pins Rust. The layout, the invariants the checks
enforce, and the code conventions are in [CLAUDE.md](CLAUDE.md),
[docs/architecture.md](docs/architecture.md) and
[docs/code-conventions.md](docs/code-conventions.md).

Built with Rust, [Ratatui](https://ratatui.rs), Tokio, and
[cornucopia](https://github.com/cornucopia-rs/cornucopia), which generates
typed Rust (`crates/queries`) from the SQL in `queries/`.

## Shout outs

- SQLC for teaching me this technique. [sqlc](https://sqlc.dev)
- The old [pg_top](https://pg_top.gitlab.io) project. I had no idea it was a thing, and this isn't an attempt at a rewrite.

---

*For development notes and future plans, see [TODO.md](TODO.md)*
