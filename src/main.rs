mod app;
mod crossterm;
mod pgutils;
mod remote;
mod ui;
use crate::remote::{add_remote, list_remotes, remove_remote, PasswordConfig, RemoteConfig};
use clap::Parser;
use std::error::Error;
use std::io;

async fn fetch_query_with_timeout<T, F, Fut>(
    query_fn: F,
    timeout: std::time::Duration,
    query_name: &str,
) -> Option<T>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<T, Box<dyn Error>>>,
{
    match tokio::time::timeout(timeout, query_fn()).await {
        Ok(Ok(rows)) => Some(rows),
        Ok(Err(e)) => {
            eprintln!("Failed to fetch {}: {}", query_name, e);
            None
        }
        Err(_) => {
            eprintln!("Timeout fetching {}", query_name);
            None
        }
    }
}

async fn fetch_query_with_error_tracking<T, F, Fut>(
    query_fn: F,
    timeout: std::time::Duration,
    query_name: &str,
) -> (Option<T>, Option<String>)
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<T, Box<dyn Error>>>,
{
    match tokio::time::timeout(timeout, query_fn()).await {
        Ok(Ok(rows)) => (Some(rows), None),
        Ok(Err(e)) => {
            let msg = format!("Failed to fetch {}: {}", query_name, e);
            eprintln!("{}", msg);
            (None, Some(msg))
        }
        Err(_) => {
            let msg = format!("Timeout fetching {}", query_name);
            eprintln!("{}", msg);
            (None, Some(msg))
        }
    }
}

async fn run_monitor_command(remote: &str, tick_rate: u64) -> Result<(), Box<dyn Error>> {
    let config = match remote::load_config() {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Failed to load config: {}", e);
            return Ok(());
        }
    };

    let remote_cfg = config.remotes.iter().find(|r| r.name == remote);
    let rcfg = match remote_cfg {
        Some(cfg) => cfg,
        None => {
            eprintln!("Remote '{}' not found in config.", remote);
            return Ok(());
        }
    };

    let password = match remote::get_or_prompt_password(rcfg) {
        Ok(pw) => pw,
        Err(e) => {
            eprintln!("Failed to get password: {}", e);
            return Ok(());
        }
    };

    let dbclient = match pgutils::DbClient::new(rcfg, &password) {
        Ok(client) => client,
        Err(e) => {
            eprintln!("Failed to create DbClient: {}", e);
            return Ok(());
        }
    };

    let tick_rate = std::time::Duration::from_millis(tick_rate);
    let fetch_timeout = std::time::Duration::from_secs(5);
    let mut app = app::App::new("pgtop", dbclient);

    // Wait for initial database connectivity
    let startup_deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        app.lock_info_rows =
            fetch_query_with_timeout(|| app.dbclient.lock_info(), fetch_timeout, "lock info").await;

        if app.lock_info_rows.is_some() {
            break;
        }

        if std::time::Instant::now() >= startup_deadline {
            eprintln!("Database appears unreachable after startup grace period. Exiting.");
            return Ok(());
        }

        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    // Prefetch all queries in parallel for better performance
    let (
        slow_queries,
        database_sizes,
        high_io_tables,
        idle_in_transaction,
        long_running_transactions,
        table_bloat,
        temp_file_usage,
        auto_vacuum_stats,
        checkpoint_stats,
        index_bloat,
        toast_stats,
        schema_by_size,
    ) = tokio::join!(
        fetch_query_with_timeout(
            || app.dbclient.slow_queries(),
            fetch_timeout,
            "slow queries"
        ),
        fetch_query_with_timeout(
            || app.dbclient.database_sizes(),
            fetch_timeout,
            "database sizes"
        ),
        fetch_query_with_timeout(
            || app.dbclient.high_io_tables(),
            fetch_timeout,
            "high IO tables"
        ),
        fetch_query_with_timeout(
            || app.dbclient.idle_in_transaction(),
            fetch_timeout,
            "idle in transaction"
        ),
        fetch_query_with_timeout(
            || app.dbclient.long_running_transactions(),
            fetch_timeout,
            "long running transactions"
        ),
        fetch_query_with_timeout(|| app.dbclient.table_bloat(), fetch_timeout, "table bloat"),
        fetch_query_with_timeout(
            || app.dbclient.temp_file_usage(),
            fetch_timeout,
            "temp file usage"
        ),
        fetch_query_with_timeout(
            || app.dbclient.auto_vacuum_stats(),
            fetch_timeout,
            "autovacuum stats"
        ),
        fetch_query_with_timeout(
            || app.dbclient.checkpoint_stats_pg17(),
            fetch_timeout,
            "checkpoint stats (pg17+)"
        ),
        fetch_query_with_timeout(|| app.dbclient.index_bloat(), fetch_timeout, "index bloat"),
        fetch_query_with_timeout(|| app.dbclient.toast_stats(), fetch_timeout, "toast stats"),
        fetch_query_with_timeout(
            || app.dbclient.schema_by_size(),
            fetch_timeout,
            "schema by size"
        )
    );

    // Fetch queries that need error tracking
    let (active_connections, active_connections_error) = fetch_query_with_error_tracking(
        || app.dbclient.active_connections(),
        fetch_timeout,
        "active connections",
    )
    .await;

    let (config_check, config_check_error) = fetch_query_with_error_tracking(
        || app.dbclient.config_check(),
        fetch_timeout,
        "config check",
    )
    .await;

    // Assign all results to app
    app.slow_queries_rows = slow_queries;
    app.database_sizes_rows = database_sizes;
    app.active_connections_rows = active_connections;
    app.active_connections_error = active_connections_error;
    app.high_io_tables_rows = high_io_tables;
    app.idle_in_transaction_rows = idle_in_transaction;
    app.long_running_transactions_rows = long_running_transactions;
    app.table_bloat_rows = table_bloat;
    app.temp_file_usage_rows = temp_file_usage;
    app.auto_vacuum_stats_rows = auto_vacuum_stats;
    app.checkpoint_stats_rows = checkpoint_stats;
    app.index_bloat_rows = index_bloat;
    app.toast_stats_rows = toast_stats;
    app.config_check_rows = config_check;
    app.config_check_error = config_check_error;
    app.schema_by_size_rows = schema_by_size;

    crossterm::run(&mut app, tick_rate).await?;
    Ok(())
}

/// Pgtop commandline args
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,
}

#[derive(clap::Subcommand, Debug)]
pub enum Commands {
    /// Monitor a remote database
    Monitor {
        /// Name of the remote to use
        remote: String,
        /// time in ms between two ticks. Used when running the main UI.
        #[clap(long, default_value_t = 1000)]
        tick_rate: u64,
    },
    /// Manage remotes (database connection profiles)
    Remote {
        #[clap(subcommand)]
        action: RemoteAction,
    },
}

#[derive(clap::Subcommand, Debug)]
pub enum RemoteAction {
    /// Add a new remote
    Add {
        /// Name of the remote
        name: String,
        /// Host address
        #[clap(long)]
        host: Option<String>,
        /// Port number
        #[clap(long)]
        port: Option<u16>,
        /// Database user
        #[clap(long)]
        user: Option<String>,
        /// Database name
        #[clap(long)]
        database: Option<String>,
    },
    /// List all remotes
    List {
        /// Show full connection info
        #[clap(long)]
        verbose: bool,
    },
    /// Remove a remote by name
    Remove {
        /// Name of the remote to remove
        name: String,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Monitor { remote, tick_rate } => run_monitor_command(remote, *tick_rate).await?,
        Commands::Remote { action } => match action {
            RemoteAction::Add {
                name,
                host,
                port,
                user,
                database,
            } => {
                let host = match host {
                    Some(h) => h.clone(),
                    None => {
                        eprintln!("--host is required");
                        return Ok(());
                    }
                };
                let port = match port {
                    Some(p) => *p,
                    None => {
                        eprintln!("--port is required");
                        return Ok(());
                    }
                };
                let user = match user {
                    Some(u) => u.clone(),
                    None => {
                        eprintln!("--user is required");
                        return Ok(());
                    }
                };
                let database = match database {
                    Some(d) => d.clone(),
                    None => {
                        eprintln!("--database is required");
                        return Ok(());
                    }
                };
                // For now, always use keyring backend with service "pgtop" and keyring_name as remote name
                let password = PasswordConfig::Keyring {
                    keyring_service: "pgtop".to_string(),
                    keyring_name: name.clone(),
                };
                let remote = RemoteConfig {
                    name: name.clone(),
                    host,
                    port,
                    user,
                    password,
                    database,
                };
                if let Err(e) = add_remote(remote) {
                    eprintln!("Failed to add remote: {}", e);
                } else {
                    println!("Remote '{}' added.", name);
                    // Show current config
                    if let Ok(remotes) = list_remotes() {
                        println!("Remotes:");
                        let _ = display_remotes(remotes, Some(false));
                    }
                }
            }
            RemoteAction::List { verbose } => match list_remotes() {
                Ok(remotes) => {
                    println!("Remotes:");
                    let mut show = false;
                    if *verbose {
                        show = true;
                    }
                    let _ = display_remotes(remotes, Some(show));
                }
                Err(e) => {
                    eprintln!("Failed to list remotes: {}", e);
                }
            },
            RemoteAction::Remove { name } => {
                match remove_remote(name) {
                    Ok(()) => {
                        println!("Remote '{}' removed.", name);
                        // Show current config
                        if let Ok(remotes) = list_remotes() {
                            let _ = display_remotes(remotes, Some(false));
                        };
                    }
                    Err(e) => {
                        eprintln!("Failed to remove remote: {}", e);
                    }
                }
            }
        },
    }
    Ok(())
}

fn display_remotes(remotes: Vec<RemoteConfig>, verbose: Option<bool>) -> io::Result<()> {
    let v = verbose.unwrap();
    for r in remotes {
        if v {
            println!("- {}@{}:{}/{}", r.user, r.host, r.port, r.database);
        } else {
            println!("- {}", r.name);
        }
    }
    Ok(())
}
