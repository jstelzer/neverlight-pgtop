# neverlight-pgtop

A terminal UI for spot-checking the health and performance of live
Postgres databases, triaging problems as they happen, and hunting for the
next incident before it does (`neverlight-pgtop hunt`). Not related to
`pg_top`.

## Features

### Multi-Pane Dashboard
- **Main Tab**: Active Connections | Lock Info + Database Sizes
- **Activity Tab**: Slow Queries | Long Transactions + Idle Transactions  
- **Stats Tab**: High I/O Tables | Checkpoint Stats + I/O by Backend
- **Health Tab**: Wraparound Risk | Replication Slots + Xmin Horizon Holders
- **Queries Tab**: Specialized analysis queries (Table Bloat, Blocking Chains, etc.)

### Hunter Mode
`neverlight-pgtop hunt <remote>` runs every check once and reports what will
cause the next incident: replication, vacuum and wraparound, configuration,
schema and security, each finding with its evidence, the risk and a fix.
Text or JSON, with an exit code for CI. See [Hunter mode](#hunter-mode).

### Real-Time Summary Bar

The top summary bar provides live database metrics updated every 15 seconds:

```
postgres@localhost:5432/mydb | PG 18.1 | TPS: 2.50 | RPS: 150.2 | WAL: 1.20 MB/s | Cache: 99.2% | Q:5s S:15s ⟳
```

#### Key Metrics Explained:

**TPS (Transactions Per Second)**
- **Source**: `xact_commit + xact_rollback` from `pg_stat_database`
- **Meaning**: Database transactions (both committed and rolled back) per second
- **Use**: Indicates overall transactional load and write activity
- **Example**: `TPS: 2.5` = 2.5 transactions/second

**RPS (Rows read Per Second)**
- **Source**: `tup_returned` from `pg_stat_database`
- **Meaning**: Live rows fetched by sequential scans plus entries returned
  by index scans, per second, for every kind of statement. Not rows sent
  to clients: a scan that filters most of its rows away still counts them
- **Use**: How much reading the server does. RPS climbing while TPS holds
  steady usually means a plan started scanning more (a lost index, stale
  statistics)
- **Example**: `RPS: 150.2` = 150 rows read per second

**WAL (bytes written to the write-ahead log per second)**
- **Source**: `wal_bytes` from `pg_stat_wal`
- **Use**: Write volume as the server pays for it: checkpoints, replication
  and archiving all scale with it

**Cache Hit Ratio**
- **Source**: `blks_hit / (blks_hit + blks_read)` from `pg_stat_database`
- **Meaning**: Percentage of block reads found in Postgres's buffer cache
  (`shared_buffers`). The rest were read through the OS, which may still
  have them in its page cache: this is not a disk hit rate
- **Use**: Higher is better (>95% is excellent); a drop means the working
  set no longer fits in `shared_buffers`
- **Color**: Green (>95%), Yellow (>85%), Red (<85%)

**Timing Display**
- **Q:5s** = Query refresh interval (5 seconds)
- **S:15s** = Stats refresh interval (15 seconds)
- **⟳** = a query is running on the server now (**○** when none is)

A pane's title says **(stale)** when its rows are older than three refresh
intervals, and **(timed out)** when its last run was cancelled for taking
too long; it keeps showing the last rows it had.

A session that isn't encrypted shows a red **PLAINTEXT** after
`user@host`: anyone on the network path can read its queries and results,
and change them. Whether the password crosses it too depends on the
server's authentication: `scram-sha-256` never sends it, `md5` sends a hash
that can be cracked offline, and `password`, `ldap`, `radius` and `pam`
send it as typed.
It's checked on every refresh, so a `prefer` connection that fell back
to plaintext shows too.

> **Note**: TPS, RPS and WAL are rates between the last two samples, timed
> by the server's clock: they appear from the second refresh, and skip an
> interval where the counters were reset rather than show a negative or
> made-up number.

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

### Layout Mode
`w` enters layout mode; plain keys act on the current tab until `Esc`
(Emacs's window keys without the `C-x`; neverlight-pgtop ignores Ctrl and
Alt chords, which belong to your editor or terminal):

| Key | Action | Key | Action |
|-----|--------|-----|--------|
| `2` | split the pane, new one below | `t` | new tab (title, then query) |
| `3` | split the pane, new one right | `T` | delete the tab |
| `0` | delete the pane | `s` | save the layout (asks a name) |
| `1` | delete the tab's other panes | `l` | load a layout |
| `o` / `O` | next / previous pane | `d` | delete a saved layout (asks y/n) |
| `^` / `v` | taller / shorter | `?` | these keys |
| `}` / `{` | wider / narrower | `Esc` | back to the tabs |

Edits change what's on screen; only `s` writes a file. Rebind any key in
the config's `layout_keys`, by action name (`enter_layout_mode`,
`split_below`, `split_right`, `delete_pane`, `only_pane`, `next_pane`,
`previous_pane`, `taller`, `shorter`, `wider`, `narrower`, `new_tab`,
`delete_tab`, `save`, `load`, `delete_layout`, `help`):

```json
{"remotes": [...], "layout_keys": {"split_below": "-", "split_right": "|"}}
```

An unknown action, a key bound twice, or a tab key (`q Q / s S ? + - = _`)
to enter layout mode stops neverlight-pgtop at startup.

### Mouse
Off by default: a program that captures the mouse stops the terminal
selecting text. Turn it on with `"mouse": true` in the config, then:
- click a tab's title to go to it, `[q] Queries` or `[?] Help` to open them
  (quitting stays a key);
- click a pane to focus it; scroll over one to move its selection;
- drag the border between two panes to resize them (never below 5% of
  their split). Most terminals still select text with
Shift held while capture is on. As with layout mode's keys, `w` then `s`
saves the result.

### Other
- `r` - Flip the focused pane between totals and per-second rates (panes with
  counters: High IO Tables, I/O by Backend, Database Counters, Checkpoint
  Stats, Database Sizes, Temp File Usage). Rates are between the last two
  refreshes; `-` until there are two, for a new row, or after a stats reset
- `?` - Show help
- `/` - Search within focused pane
- `Q` / `Esc` - Quit neverlight-pgtop

## Installation

```bash
git clone https://github.com/jstelzer/neverlight-pgtop.git
cd neverlight-pgtop
cargo build --release --locked -p neverlight-pgtop

./target/release/neverlight-pgtop monitor mydb
```

Release binaries (Linux x86_64 glibc and musl, Linux arm64 musl, macOS
universal) are on the GitHub releases page, with build provenance: `gh
attestation verify FILE -R jstelzer/neverlight-pgtop`.

For a host too small to build on (a t4g.nano, say), build a static Linux
binary elsewhere and copy it over; zig and cargo-zigbuild come from mise:

```bash
mise install
just build-linux arm64     # or x86_64
scp target/aarch64-unknown-linux-musl/release/neverlight-pgtop host:
```

### Shell completion

Subcommands, flags, `--sslmode` values, your remotes' names and your
layouts' names (built in and saved) complete on Tab in bash, zsh and fish.
Add the line for your shell to its startup file:

```sh
source <(COMPLETE=bash neverlight-pgtop)       # ~/.bashrc
source <(COMPLETE=zsh neverlight-pgtop)        # ~/.zshrc
COMPLETE=fish neverlight-pgtop | source        # ~/.config/fish/config.fish
```

Names are read from the config on each Tab, so a new remote completes
straight away. Completion only reads that file: it never touches the
keyring or a server.

## Configuration

### Remote Setup
```bash
# Add a database connection. On first connect neverlight-pgtop asks for the password
# and keeps it in the system keyring; PGPASSWORD, if set, wins.
neverlight-pgtop remote add mydb --host db.example.com --port 5432 --user foo --database whatever

# TLS: --sslmode disable | prefer (default) | require | verify-full.
# Only verify-full checks the server's certificate; --root-cert trusts a
# CA bundle (an RDS one, say) instead of the OS store.
neverlight-pgtop remote add prod --host prod.example.com --sslmode verify-full --root-cert ~/certs/rds.pem

# Behind RDS Proxy or pgbouncer, which refuse startup options, the default
# --limits-via auto applies neverlight-pgtop's limits with SET instead (see below).
neverlight-pgtop remote add proxied --host my-proxy.proxy-xyz.us-east-1.rds.amazonaws.com --limits-via auto

neverlight-pgtop remote list
neverlight-pgtop remote remove mydb
neverlight-pgtop monitor mydb
```

### What neverlight-pgtop does to the server

Every session neverlight-pgtop opens is read-only, with `statement_timeout`
10 s, `lock_timeout` 1 s and `idle_in_transaction_session_timeout` 10 s,
shows in `pg_stat_activity` as `application_name = neverlight-pgtop`, and
there are at most 4. One query runs at a time (`concurrent_queries`, at most
the pool's size). Panes showing the same query share one run, a query still
running is never started again, a slow one is refreshed less often, and a
pane you leave has its query cancelled on the server. neverlight-pgtop
checks the server applied them before it starts, and won't run if it didn't
(a connection pooler dropping startup options, say). Each remote's `limits`
in the config file can change them.

The limits go in the connection's startup packet, so they hold from the
first statement. RDS Proxy and pgbouncer refuse startup options; there
neverlight-pgtop applies the same limits with `SET` on each new connection,
before using it, and the check above still has to pass. `--limits-via` (the
remote's `limits_via`) picks: `auto` (default: the startup packet, or `SET`
where it's refused), `startup` or `set`. Through RDS Proxy, `SET` pins each
of neverlight-pgtop's sessions (at most 4) to one database connection, which
is expected. For a hard guarantee, connect as a role that can't write, such
as one granted only `pg_monitor`.

### When the server goes away

neverlight-pgtop keeps running when the server restarts, fails over, or a
proxy closes its idle connections, and reconnects by itself:
- each pane keeps its last rows, marked `offline` with their age;
- the top bar says `reconnecting (attempt n, next in Ns): <why>`.

While the server's away, neverlight-pgtop makes one connect attempt at a
time, and none until a backoff runs out. The backoff doubles from 1 s to 30
s, with jitter. Every new connection has its limits checked before it's
used, so a server that comes back without them (behind a pooler that drops
startup options, say) is refused, and the top bar says so.

### Passwords and config
A remote's password comes from its `auth` source (`--auth` on `remote add`),
never from the config file:
- `keyring` (default): `PGPASSWORD` if set, else the system keyring
  (Keychain on macOS, the Secret Service on Linux), asked for once and kept
  there.
- `env`: `PGPASSWORD`, which must be set.
- `command`: a shell command that prints the password (`--password-command
  'vault read -field=password secret/db'`), run for each new connection. Its
  output is never shown or stored; when it fails, neverlight-pgtop shows its
  stderr.
- `rds-iam`: an RDS IAM auth token, signed with your AWS credentials
  (`--aws-profile`, else the default chain: SSO, `credential_process`, keys,
  the environment, an instance role) for the endpoint's region (`--region`
  to override). Needs `--sslmode verify-full`: the token is a credential, so
  it only goes to a server whose certificate checks out. RDS Proxy's
  verifies against the OS trust store; an RDS instance's needs `--root-cert`
  with the RDS CA bundle. A token is reused for new connections for up to 10
  minutes, then signed again. When the AWS credentials run out, the top bar
  says so: `aws sso login --profile <p>` for an SSO profile (or one whose
  `source_profile` is), otherwise to refresh that profile's credentials (an
  MFA role session, a `credential_process`), with the provider's own error.
  Connections already open keep working, and neverlight-pgtop picks up the
  new credentials on its own. `neverlight-pgtop monitor <remote>
  --aws-profile <p>` signs with another profile for one run.

```sh
neverlight-pgtop remote add prod --host my-proxy.proxy-abc123.us-east-1.rds.amazonaws.com \
    --user neverlight_pgtop_monitor --sslmode verify-full --root-cert ~/certs/rds.pem \
    --auth rds-iam --aws-profile prod-readonly
```

The config file is private to you (directory 0700, file 0600):
- `~/.config/neverlight-pgtop/config.json` on Linux and macOS
  (`$XDG_CONFIG_HOME/neverlight-pgtop/config.json` if that is set)

### Layouts
The tabs below are the built-in `default` layout. `minimal` is one pane,
Active Connections refreshed every 30 s, for a server already in trouble:

```sh
neverlight-pgtop monitor prod --layout minimal
```

A remote's `"layout": "<name>"` in the config picks one without the flag.
Your own go in `~/.config/neverlight-pgtop/layouts/<name>.json` (one named
`default` replaces the built-in). A tab is a tree of splits; `rows` stacks
`first` above `second`, `columns` puts it to the left, `ratio` is `first`'s
percent; a pane names a query by its catalog name and may refresh on its own
interval:

```json
{"tabs": [{"title": "Triage", "root":
  {"rows": {"ratio": 60,
    "first": {"pane": {"query": "active_connections"}},
    "second": {"columns": {"ratio": 50,
      "first": {"pane": {"query": "blocking_chains"}},
      "second": {"pane": {"query": "wait_events", "refresh_seconds": 15}}}}}}}]}
```

Query names are the ones in `apps/tui/layouts/default.json`, or any
`DbClient` method listed in `apps/tui/src/catalog.rs`. A layout that doesn't
parse, or names a query that doesn't exist, stops neverlight-pgtop before it
connects, with the file and the place in it. The Queries tab always follows
the layout's tabs.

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
- **Checkpoint Stats** (bottom left): from `pg_stat_checkpointer`: timed vs
  requested checkpoints (a high requested share means `max_wal_size` is too
  small), time per checkpoint, buffers written, a standby's restartpoints
- **I/O by Backend** (bottom right): from `pg_stat_io`, who reads, writes,
  extends and fsyncs, by backend type, object and context; client backends
  writing or fsyncing for themselves means the background writer and
  checkpointer aren't keeping up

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
- **Table Bloat**: Estimated heap bloat per table, from planner statistics
  (cheap, as current as the last ANALYZE). Tables the role can't read
  statistics for are counted in a last row, not left out silently
- **Toast Usage**: TOAST table statistics
- **Temp File Usage**: Temp files per database: work that spilled past
  `work_mem`. `r` shows the spill per second
- **Config Check**: PostgreSQL configuration review. Limits neverlight-pgtop
  sets on its own session are marked as such, not judged
- **Schema by Size**: Database schema size breakdown
- **Blocking Chains**: who waits on whom, from `pg_blocking_pids()`,
  including the queue behind waiting DDL
- **Largest Tables** / **Largest Indexes**
- **Prepared Transactions**: two-phase transactions never committed or
  rolled back (they hold locks and the xmin horizon across restarts)
- **Wait Events**: what active backends are waiting on right now
- **Connection Headroom**: client connections against `max_connections` less
  the reserved slots, by state and by top user, application and client
- **Top Statements**: from `pg_stat_statements`, the top five by total time,
  mean time, calls, blocks read and temp blocks written; says so if the
  extension isn't installed or preloaded
- **Replication Lag**: each standby's unsent, unflushed and unreplayed bytes
  and its write/flush/replay lag
- **WAL Archiver**: whether `archive_command` is failing, and how many
  segments wait to be archived
- **Database Counters**: per database, checksum failures, deadlocks,
  recovery conflicts, killed and fatal sessions, rollback ratio
- **Maintenance Progress**: VACUUM, ANALYZE, CREATE INDEX, CLUSTER, base
  backups and COPY running now, with phase and percent done
- **Autovacuum Stats**: autovacuum workers running now, with their progress
- **Invalid Indexes**: left by a failed `CREATE INDEX CONCURRENTLY`; no read
  uses them, writes may still maintain them
- **Unused Indexes**: never scanned since the stats were reset, and needed
  by no constraint (counts are per server: check standbys before dropping)
- **Sequences Near Limit**: past half their range, where the range ends at
  the sequence's limit or sooner at the `int2`/`int4` column it feeds
- **Vacuum Overdue**: tables past autovacuum's own threshold (with their
  reloptions) for dead or inserted rows, and still not vacuumed
- **Settings Not in Effect**: settings waiting for a restart, rejected
  config entries, `pg_hba.conf`/`pg_ident.conf` lines with errors

## Hunter mode

`neverlight-pgtop monitor` shows what the server is doing. `neverlight-pgtop
hunt` looks for what will cause its next incident: it runs every check once
and prints a report.

```sh
neverlight-pgtop hunt prod                     # text, worst first
neverlight-pgtop hunt prod --json              # for CI and audits ("schema": 1)
neverlight-pgtop hunt prod --fail-on critical  # exit 1 only for critical findings
```

Each finding gives:
- its severity, and whether it's a **fact** (a demonstrably bad state) or
  **advice** (depends on the workload);
- the object, the evidence read from the server, the risk, and a fix.

neverlight-pgtop never applies a fix. Hunts run under the same session
limits as monitoring: read-only, one query at a time.

```
[HIGH] Unbounded WAL retention  (replication.slot_unbounded_retention)
  Object:   replication slot 'migration_2024'
  Evidence: type=physical, active=false, wal_status=extended, retained_wal=47.2 GiB, max_slot_wal_keep_size=-1
  Risk:     The slot can keep WAL until the disk fills: nothing caps it, and nothing is consuming it.
  Fix:      Find out whether its consumer still exists; drop the slot if not. Set max_slot_wal_keep_size.
```

| Rule | Severity |
|---|---|
| `configuration.durability` | `fsync` off critical; `full_page_writes` off high (not on Aurora); `synchronous_commit` off medium |
| `configuration.not_in_effect` | a rejected config line high; a setting waiting for a restart medium |
| `replication.slot_lost` | `wal_status` lost critical, unreserved high |
| `replication.slot_unbounded_retention` | an inactive slot with no `max_slot_wal_keep_size`: high from 1 GiB kept, else medium |
| `replication.archive_failing` | `archive_command` failing: high (not on Aurora) |
| `vacuum.wraparound` | XID or multixact age: critical from 50% of 2^31; high past 1.5 × the freeze max age |
| `vacuum.xmin_held` | an xmin holder: high from 100M XIDs, medium from 10M |
| `vacuum.autovacuum_off` | `autovacuum` or `track_counts` off high; a table with it off medium |
| `vacuum.autovacuum_unreachable` | a table's own threshold above its row count (vacuum or analyze): medium once changed rows pass the server's default trigger, else low; its insert-driven vacuum off: low |
| `operations.prepared_xact_stale` | a prepared transaction: high after 1 h, medium after 5 min |
| `operations.invalid_index` | high if still maintained on writes, else medium |
| `schema.sequence_exhaustion` | critical from 98% used, high from 90%, medium from 75% |
| `schema.fk_unindexed` | **advice**: a foreign key no index leads with; medium from a 100 MiB referencing table, low from 1 MiB |
| `schema.index_duplicate` | the same index twice: medium from 1 GiB, else low |
| `schema.index_redundant` | **advice**: a plain btree whose columns lead another's: low. One finding an index, naming every index that covers it |
| `security.definer_search_path` | a `SECURITY DEFINER` function with no `search_path` of its own: high |
| `security.public_create` | a schema where `PUBLIC` can `CREATE`: high |
| `security.privileged_login` | a login role with `SUPERUSER` or `BYPASSRLS`: high |
| `security.public_grants` | objects granted to `PUBLIC`, one finding a schema: high if any grant writes, else medium. Evidence counts each privilege, names every object, and says whether `PUBLIC` can use the schema |
| `performance.checkpoint_pressure` | **advice**: checkpoints requested (`max_wal_size` reached, `CHECKPOINT`) rather than timed, from 10 since the reset: medium from half, low from a fifth. Not on Aurora |
| `performance.temp_file_churn` | **advice**: temp files a day since the database's statistics were reset: medium from 100 GiB, low from 1 GiB. Never reset: no rate; low from 10 GiB in all |
| `configuration.work_mem_overcommit` | **advice**: `work_mem` × `max_connections` against the host's memory less `shared_buffers`: medium past 4×, low past 1×. Needs the remote's `memory` |

Coverage limits, on purpose, not a claim that what they leave out is
safe:
- `security.privileged_login` skips the role the cluster was created with
  (oid 10: `postgres`, or `rdsadmin` on RDS). It only sees attributes on
  the role itself; reaching one through membership and `SET ROLE` isn't
  checked yet.
- `security.public_grants` skips an extension's objects: their grants are
  the extension's design (`pg_stat_statements` grants `SELECT` to
  `PUBLIC`). An extension's `SECURITY DEFINER` functions are reported,
  naming the extension.
- `security.definer_search_path` checks that a function has a
  `search_path`, not that it's safe (a writable schema on it, `pg_temp`
  ahead of `pg_catalog`).

- `configuration.work_mem_overcommit` needs the host's memory, which SQL
  can't see: give it with `remote add --memory 16GiB` (or `"memory":
  "16GiB"` in `config.json`). Without it the check reports `not checked`.
  It weighs the settings this session sees: a role's own `work_mem`
  isn't.
- Rates are over the statistics' window since their last reset, so a
  recent reset makes a short burst look like a habit, and an old one
  averages a new problem away. Each finding gives its window.
- Nothing compares `max_connections` with the most connections ever
  open: Postgres keeps no peak, and one hunt is one moment. That waits
  for baselines, which record hunts over time.

Index, table and sequence checks look at the database the remote connects
to. A check that needs a privilege the role lacks says what it couldn't
see: `partial` or `not checked`, never a silent pass.

Exit codes:
- **0:** nothing at `--fail-on` (default `high`) or worse. Facts only;
  `--fail-on-advice` counts advice too.
- **1:** a finding at `--fail-on` or worse.
- **2:** the hunt couldn't run (connection, credentials, limits), or a
  check's query failed.

## Requirements

- PostgreSQL 17, 18 or 19
- A role in `pg_monitor` (every query is tested as one). Reading the
  config files for Settings Not in Effect needs superuser or EXECUTE on
  `pg_show_all_file_settings()`, `pg_hba_file_rules()` and
  `pg_ident_file_mappings()`; without it the pane says what it couldn't
  check.
- Terminal with color support

### A monitoring login

```sql
CREATE ROLE neverlight_pgtop_monitor LOGIN;   -- PASSWORD '...' unless it signs in by IAM
GRANT pg_monitor TO neverlight_pgtop_monitor;
GRANT rds_iam TO neverlight_pgtop_monitor;    -- RDS/Aurora, to sign in with --auth rds-iam
```

`pg_monitor` includes `pg_read_all_stats`, which is what lets a role see
other sessions. Without it, `pg_stat_activity` shows their queries as
`<insufficient privilege>` and nulls their state, times and wait events, and
`pg_stat_statements` hides other users' query text. The activity panes would
look nearly empty, as if the server were idle. neverlight-pgtop checks at
each top bar sample: the top bar says `limited: no pg_read_all_stats`, and
each pane built on those views has a line over it with the grant that fixes
it. A grant made while neverlight-pgtop runs shows at the next sample.

With the grant, the role reads every session's query text, and a query's
text can hold literal values (an email in a `WHERE` clause). That's what a
monitoring login is for; weigh it where those values matter.

On RDS, an IAM login also needs an IAM policy allowing `rds-db:connect` on
`arn:aws:rds-db:<region>:<account>:dbuser:<resource-id>/neverlight_pgtop_monitor`,
where the resource id is the proxy's (`prx-...`) when signing in through
RDS Proxy, else the cluster's or instance's.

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
