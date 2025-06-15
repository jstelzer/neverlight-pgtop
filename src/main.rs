mod app;
mod crossterm;
mod pgutils;
mod remote;
mod ui;
use crate::crossterm::run;
use clap::Parser;
use std::{error::Error, time::Duration};

/// Pgtop commandline args
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
pub struct Cli {
    /// time in ms between two ticks. Used when running the main UI.
    #[clap(long, default_value_t = 250)]
    pub tick_rate: u64,

    #[clap(subcommand)]
    pub command: Option<Commands>,
}

#[derive(clap::Subcommand, Debug)]
pub enum Commands {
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


fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match &cli.command {
        Some(Commands::Remote { action }) => match action {
            RemoteAction::Add { name, host, port, user, database } => {
                use remote::{add_remote, RemoteConfig, PasswordConfig, list_remotes};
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
                        for r in remotes {
                            println!("- {}@{}:{}/{}", r.user, r.host, r.port, r.database);
                        }
                    }
                }
            }
            RemoteAction::List { verbose } => {
                use remote::list_remotes;
                match list_remotes() {
                    Ok(remotes) => {
                        println!("Remotes:");
                        for r in remotes {
                            if *verbose {
                                println!("- {}@{}:{}/{}", r.user, r.host, r.port, r.database);
                            } else {
                                println!("- {}", r.name);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to list remotes: {}", e);
                    }
                }
            }
            RemoteAction::Remove { name } => {
                use remote::{remove_remote, list_remotes};
                match remove_remote(name) {
                    Ok(()) => {
                        println!("Remote '{}' removed.", name);
                        // Show current config
                        if let Ok(remotes) = list_remotes() {
                            println!("Remotes:");
                            for r in remotes {
                                println!("- {}@{}:{}/{}", r.user, r.host, r.port, r.database);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to remove remote: {}", e);
                    }
                }
            }
        },
        None => {
            let tick_rate = Duration::from_millis(cli.tick_rate);
            run(tick_rate)?;
        }
    }
    Ok(())
}
