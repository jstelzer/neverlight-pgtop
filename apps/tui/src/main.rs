mod app;
mod catalog;
mod completions;
mod crossterm;
mod jobs;
mod keys;
mod layout;
mod layout_mode;
mod mouse;
mod password;
mod query_system;
mod rates;
#[cfg(test)]
mod render_tests;
mod state;
mod ui;
use clap::{CommandFactory, Parser};
use clap_complete::engine::ArgValueCandidates;
use pgtop_core::config::{
    Auth, LimitsVia, RemoteConfig, SessionLimits, SslMode, TimingConfig, TlsConfig, add_remote,
    list_remotes, remove_remote,
};
use std::error::Error;
use std::path::PathBuf;

async fn run_monitor_command(
    remote: &str,
    layout: Option<&str>,
    tick_rate: u64,
) -> Result<(), Box<dyn Error>> {
    // Use new simplified system
    use crate::app::App;

    let config =
        pgtop_core::config::load_config().map_err(|e| format!("failed to load config: {e}"))?;
    let Some(rcfg) = config.remotes.iter().find(|r| r.name == remote) else {
        return Err(format!("remote '{remote}' not found in config").into());
    };
    // The layout before the password and the connection: a typo in it is
    // reported without touching the server.
    let layout_name = layout.or(rcfg.layout.as_deref()).unwrap_or("default");
    let layout = layout::load(layout_name).map_err(|e| format!("layout: {e}"))?;
    let keys = keys::LayoutKeys::from_config(&config.layout_keys)?;
    let password = password::source(rcfg).map_err(|e| format!("failed to get password: {e}"))?;
    let dbclient = pgtop_core::db::DbClient::new(rcfg, password)
        .map_err(|e| format!("failed to set up the connection: {e}"))?;
    // Connect once before the UI starts: a bad password or TLS failure shows
    // here, and so does a server (or pooler) that didn't apply the session
    // limits, in which case pgtop doesn't run.
    let guards = dbclient
        .verify_session(&rcfg.limits)
        .await
        .map_err(|e| format!("{remote}: {}", pgtop_core::db::describe(e.as_ref())))?;

    let tick_rate = std::time::Duration::from_millis(tick_rate);
    let mut app = App::new("pgtop - simplified architecture", dbclient, rcfg, layout);
    app.keys = keys;
    app.connection_info.transport = Some(state::Transport::from_ssl(guards.ssl));
    app.layout_name = layout_name.to_string();

    crossterm::run(&mut app, tick_rate, config.mouse).await?;

    // Save timing settings before exiting
    if let Err(e) = app.save_timing_settings(remote) {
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
        #[clap(add = ArgValueCandidates::new(completions::remotes))]
        remote: String,
        /// time in ms between two ticks. Used when running the main UI.
        #[clap(long, default_value_t = 1000)]
        tick_rate: u64,
        /// The layout to show: a saved one (~/.config/pgtop/layouts/<name>.json)
        /// or a built-in (default, minimal). Overrides the remote's `layout`.
        #[clap(long, add = ArgValueCandidates::new(completions::layouts))]
        layout: Option<String>,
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
        /// TLS: disable, prefer (default), require or verify-full. Only
        /// verify-full checks the server's certificate.
        #[clap(long, default_value = "prefer", add = ArgValueCandidates::new(completions::sslmodes))]
        sslmode: SslMode,
        /// PEM bundle of the CAs to trust for verify-full, instead of the
        /// OS trust store
        #[clap(long)]
        root_cert: Option<PathBuf>,
        /// How pgtop's session limits reach the server: auto (default:
        /// startup options, or SET where they're refused, as by RDS Proxy
        /// and pgbouncer), startup or set
        #[clap(long, default_value = "auto", add = ArgValueCandidates::new(completions::limits_vias))]
        limits_via: LimitsVia,
        /// Where the password comes from: keyring (default: PGPASSWORD if
        /// set, else the keyring, asked for once), env (PGPASSWORD) or
        /// command (--password-command's output, run for each connection)
        #[clap(long, default_value = "keyring", add = ArgValueCandidates::new(completions::auths))]
        auth: String,
        /// For --auth command: a shell command that prints the password
        #[clap(long)]
        password_command: Option<String>,
    },
    /// List all remotes
    List,
    /// Remove a remote
    Remove {
        /// Name of the remote to remove
        #[clap(add = ArgValueCandidates::new(completions::remotes))]
        name: String,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // `COMPLETE=bash|zsh|fish pgtop`: the shell's registration script, or on
    // Tab its candidates; either way this exits here (completions.rs).
    clap_complete::CompleteEnv::with_factory(Cli::command).complete();
    let cli = Cli::parse();
    match &cli.command {
        Commands::Monitor {
            remote,
            tick_rate,
            layout,
        } => run_monitor_command(remote, layout.as_deref(), *tick_rate).await?,
        Commands::Remote { action } => match action {
            RemoteAction::Add {
                name,
                host,
                port,
                user,
                database,
                sslmode,
                root_cert,
                limits_via,
                auth,
                password_command,
            } => {
                let auth = Auth::from_flags(auth, password_command.as_deref())?;
                let remote = RemoteConfig {
                    name: name.clone(),
                    host: host.clone(),
                    port: *port,
                    user: user.clone(),
                    database: database.clone(),
                    tls: TlsConfig {
                        mode: *sslmode,
                        root_cert: root_cert.clone(),
                    },
                    limits: SessionLimits::default(),
                    limits_via: *limits_via,
                    auth,
                    timing: TimingConfig::default(),
                    layout: None,
                };
                add_remote(remote)?;
            }
            RemoteAction::List => {
                let remotes = list_remotes()?;
                for remote in remotes {
                    println!(
                        "{}: {}@{}:{}/{} sslmode={} limits_via={} auth={}",
                        remote.name,
                        remote.user,
                        remote.host,
                        remote.port,
                        remote.database,
                        remote.tls.mode,
                        remote.limits_via,
                        remote.auth.kind()
                    );
                }
            }
            RemoteAction::Remove { name } => remove_remote(name)?,
        },
    }

    Ok(())
}
