mod app;
mod crossterm;
mod pgutils;
mod remote;
mod ui;
use crate::remote::{add_remote, list_remotes, remove_remote, PasswordConfig, RemoteConfig};
use clap::Parser;
use std::error::Error;
use std::io;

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
        Commands::Monitor { remote, tick_rate } => {
            let config = match remote::load_config() {
                Ok(cfg) => cfg,
                Err(e) => {
                    eprintln!("Failed to load config: {}", e);
                    return Ok(());
                }
            };
            let remote_cfg = config.remotes.iter().find(|r| &r.name == remote);
            if let Some(rcfg) = remote_cfg {
                // Get password, prompting and storing in keyring if needed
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
                let tick_rate = std::time::Duration::from_millis(*tick_rate);
                let fetch_timeout = std::time::Duration::from_secs(5);
                let mut app = app::App::new("pgtop", dbclient);
                // Fetch lock_info_rows for initial display, with a startup grace period.
                let startup_deadline =
                    std::time::Instant::now() + std::time::Duration::from_secs(5);
                loop {
                    app.lock_info_rows =
                        match tokio::time::timeout(fetch_timeout, app.dbclient.lock_info()).await {
                            Ok(Ok(rows)) => Some(rows),
                            Ok(Err(e)) => {
                                eprintln!("Failed to fetch lock info: {}", e);
                                None
                            }
                            Err(_) => {
                                eprintln!("Timeout fetching lock info");
                                None
                            }
                        };
                    if app.lock_info_rows.is_some() {
                        break;
                    }
                    if std::time::Instant::now() >= startup_deadline {
                        eprintln!(
                            "Database appears unreachable after startup grace period. Exiting."
                        );
                        return Ok(());
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                }

                // Prefetch slow_queries and database_sizes for basic displays
                app.slow_queries_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.slow_queries()).await {
                        Ok(Ok(rows)) => Some(rows),
                        Ok(Err(e)) => {
                            eprintln!("Failed to fetch slow queries: {}", e);
                            None
                        }
                        Err(_) => {
                            eprintln!("Timeout fetching slow queries");
                            None
                        }
                    };
                app.database_sizes_rows = match tokio::time::timeout(
                    fetch_timeout,
                    app.dbclient.database_sizes(),
                )
                .await
                {
                    Ok(Ok(rows)) => Some(rows),
                    Ok(Err(e)) => {
                        eprintln!("Failed to fetch database sizes: {}", e);
                        None
                    }
                    Err(_) => {
                        eprintln!("Timeout fetching database sizes");
                        None
                    }
                };
                // Prefetch remaining supported queries
                app.active_connections_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.active_connections())
                        .await
                    {
                        Ok(Ok(rows)) => {
                            app.active_connections_error = None;
                            Some(rows)
                        }
                        Ok(Err(e)) => {
                            let msg = format!("Failed to fetch active connections: {}", e);
                            eprintln!("{}", msg);
                            app.active_connections_error = Some(msg);
                            None
                        }
                        Err(_) => {
                            let msg = "Timeout fetching active connections".to_string();
                            eprintln!("{}", msg);
                            app.active_connections_error = Some(msg);
                            None
                        }
                    };
                app.high_io_tables_rows = match tokio::time::timeout(
                    fetch_timeout,
                    app.dbclient.high_io_tables(),
                )
                .await
                {
                    Ok(Ok(rows)) => Some(rows),
                    Ok(Err(e)) => {
                        eprintln!("Failed to fetch high IO tables: {}", e);
                        None
                    }
                    Err(_) => {
                        eprintln!("Timeout fetching high IO tables");
                        None
                    }
                };
                app.idle_in_transaction_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.idle_in_transaction())
                        .await
                    {
                        Ok(Ok(rows)) => Some(rows),
                        Ok(Err(e)) => {
                            eprintln!("Failed to fetch idle in transaction: {}", e);
                            None
                        }
                        Err(_) => {
                            eprintln!("Timeout fetching idle in transaction");
                            None
                        }
                    };
                app.long_running_transactions_rows = match tokio::time::timeout(
                    fetch_timeout,
                    app.dbclient.long_running_transactions(),
                )
                .await
                {
                    Ok(Ok(rows)) => Some(rows),
                    Ok(Err(e)) => {
                        eprintln!("Failed to fetch long running transactions: {}", e);
                        None
                    }
                    Err(_) => {
                        eprintln!("Timeout fetching long running transactions");
                        None
                    }
                };
                app.table_bloat_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.table_bloat()).await {
                        Ok(Ok(rows)) => Some(rows),
                        Ok(Err(e)) => {
                            eprintln!("Failed to fetch table bloat: {}", e);
                            None
                        }
                        Err(_) => {
                            eprintln!("Timeout fetching table bloat");
                            None
                        }
                    };
                app.temp_file_usage_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.temp_file_usage()).await
                    {
                        Ok(Ok(rows)) => Some(rows),
                        Ok(Err(e)) => {
                            eprintln!("Failed to fetch temp file usage: {}", e);
                            None
                        }
                        Err(_) => {
                            eprintln!("Timeout fetching temp file usage");
                            None
                        }
                    };
                app.auto_vacuum_stats_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.auto_vacuum_stats())
                        .await
                    {
                        Ok(Ok(rows)) => Some(rows),
                        Ok(Err(e)) => {
                            eprintln!("Failed to fetch autovacuum stats: {}", e);
                            None
                        }
                        Err(_) => {
                            eprintln!("Timeout fetching autovacuum stats");
                            None
                        }
                    };
                app.checkpoint_stats_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.checkpoint_stats_pg17())
                        .await
                    {
                        Ok(Ok(rows)) => Some(rows),
                        Ok(Err(e)) => {
                            eprintln!("Failed to fetch checkpoint stats (pg17+): {}", e);
                            None
                        }
                        Err(_) => {
                            eprintln!("Timeout fetching checkpoint stats (pg17+)");
                            None
                        }
                    };
                app.index_bloat_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.index_bloat()).await {
                        Ok(Ok(rows)) => Some(rows),
                        Ok(Err(e)) => {
                            eprintln!("Failed to fetch index bloat: {}", e);
                            None
                        }
                        Err(_) => {
                            eprintln!("Timeout fetching index bloat");
                            None
                        }
                    };
                app.toast_stats_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.toast_stats()).await {
                        Ok(Ok(rows)) => Some(rows),
                        Ok(Err(e)) => {
                            eprintln!("Failed to fetch toast stats: {}", e);
                            None
                        }
                        Err(_) => {
                            eprintln!("Timeout fetching toast stats");
                            None
                        }
                    };
                // Prefetch config check so Queries tab can display results or errors
                app.config_check_rows =
                    match tokio::time::timeout(fetch_timeout, app.dbclient.config_check()).await {
                        Ok(Ok(rows)) => {
                            app.config_check_error = None;
                            Some(rows)
                        }
                        Ok(Err(e)) => {
                            let msg = format!("Failed to fetch config check: {}", e);
                            eprintln!("{}", msg);
                            app.config_check_error = Some(msg);
                            None
                        }
                        Err(_) => {
                            let msg = "Timeout fetching config check".to_string();
                            eprintln!("{}", msg);
                            app.config_check_error = Some(msg);
                            None
                        }
                    };
                crossterm::run(&mut app, tick_rate).await?;
            } else {
                eprintln!("Remote '{}' not found in config.", remote);
                return Ok(());
            }
        }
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
                        let _ = if let Ok(remotes) = list_remotes() {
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
