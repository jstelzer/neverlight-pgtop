mod app;
mod crossterm;
mod pgutils;
mod query_system;
mod remote;
mod ui;
use crate::remote::{add_remote, list_remotes, remove_remote, PasswordConfig, RemoteConfig};
use clap::Parser;
use std::error::Error;

#[allow(dead_code)]
async fn fetch_query_with_timeout<F, Fut, T>(
    query_fn: F,
    timeout: std::time::Duration,
    description: &str,
) -> Option<Vec<T>>
where
    F: FnOnce() -> Fut + Clone,
    Fut: std::future::Future<Output = Result<Vec<T>, Box<dyn Error>>>,
{
    match tokio::time::timeout(timeout, query_fn()).await {
        Ok(Ok(result)) => Some(result),
        Ok(Err(e)) => {
            eprintln!("Error fetching {}: {}", description, e);
            None
        }
        Err(_) => {
            eprintln!("Timeout fetching {} after {:?}", description, timeout);
            None
        }
    }
}

#[allow(dead_code)]
async fn fetch_query_with_error_tracking<F, Fut, T>(
    query_fn: F,
    timeout: std::time::Duration,
    description: &str,
) -> (Option<Vec<T>>, Option<String>)
where
    F: FnOnce() -> Fut + Clone,
    Fut: std::future::Future<Output = Result<Vec<T>, Box<dyn Error>>>,
{
    match tokio::time::timeout(timeout, query_fn()).await {
        Ok(Ok(result)) => (Some(result), None),
        Ok(Err(e)) => {
            let error_msg = format!("Error fetching {}: {}", description, e);
            eprintln!("{}", error_msg);
            (None, Some(e.to_string()))
        }
        Err(_) => {
            let error_msg = format!("Timeout fetching {} after {:?}", description, timeout);
            eprintln!("{}", error_msg);
            (None, Some(error_msg))
        }
    }
}

async fn run_monitor_command(
    remote: &str,
    tick_rate: u64,
    _use_v2: bool,
) -> Result<(), Box<dyn Error>> {
    // Use new simplified system
    use crate::app::App;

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
    let mut app = App::new("pgtop - simplified architecture", dbclient, rcfg);

    // Initialize connection info (fetch PostgreSQL version, etc.)
    app.update_connection_info().await;

    crossterm::run(&mut app, tick_rate).await?;
    
    // Save timing settings before exiting
    if let Err(e) = app.save_timing_settings(&remote) {
        eprintln!("Warning: Failed to save timing settings: {}", e);
    }
    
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
        /// Use the new simplified architecture (proof-of-concept)
        #[clap(long)]
        v2: bool,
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
        /// Name to save the remote as
        name: String,
        /// Host to connect to (default: localhost)
        #[clap(long, default_value = "localhost")]
        host: String,
        /// Port to connect to (default: 5432)
        #[clap(long, default_value_t = 5432)]
        port: u16,
        /// Username (default: postgres)
        #[clap(long, default_value = "postgres")]
        user: String,
        /// Database name (default: postgres)
        #[clap(long, default_value = "postgres")]
        database: String,
        /// Store password in keyring (default) or plaintext
        #[clap(long)]
        plaintext_password: Option<String>,
    },
    /// List all remotes
    List,
    /// Remove a remote
    Remove {
        /// Name of the remote to remove
        name: String,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Monitor {
            remote,
            tick_rate,
            v2,
        } => run_monitor_command(remote, *tick_rate, *v2).await?,
        Commands::Remote { action } => match action {
            RemoteAction::Add {
                name,
                host,
                port,
                user,
                database,
                plaintext_password,
            } => {
                let password_config = if let Some(pwd) = plaintext_password {
                    PasswordConfig::Plaintext { value: pwd.clone() }
                } else {
                    PasswordConfig::Keyring {
                        keyring_service: "pgtop".to_string(),
                        keyring_name: name.clone(),
                    }
                };
                let remote = RemoteConfig {
                    name: name.clone(),
                    host: host.clone(),
                    port: *port,
                    user: user.clone(),
                    database: database.clone(),
                    password: password_config,
                    timing: crate::remote::TimingConfig::default(),
                };
                add_remote(remote)?;
            }
            RemoteAction::List => {
                let remotes = list_remotes()?;
                for remote in remotes {
                    println!(
                        "{}: {}@{}:{}/{}",
                        remote.name, remote.user, remote.host, remote.port, remote.database
                    );
                }
            }
            RemoteAction::Remove { name } => remove_remote(name)?,
        },
    }

    Ok(())
}
