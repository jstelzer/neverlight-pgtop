mod app;
mod catalog;
mod completions;
mod crossterm;
mod hunt;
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
use neverlight_pgtop_core::config::{
    Auth, AuthFlags, LimitsVia, RemoteConfig, SessionLimits, SslMode, TimingConfig, TlsConfig,
    add_remote, list_remotes, remove_remote,
};
use neverlight_pgtop_core::size::ByteSize;
use std::error::Error;
use std::path::PathBuf;

/// The remote's pool, connected once: a bad password or TLS failure shows
/// here, and so does a server (or pooler) that didn't apply the session
/// limits, in which case neverlight-pgtop doesn't run.
pub async fn connect(
    rcfg: &RemoteConfig,
    aws_profile: Option<&str>,
) -> Result<
    (
        neverlight_pgtop_core::db::DbClient,
        neverlight_pgtop_core::db::SessionGuards,
    ),
    Box<dyn Error>,
> {
    let password = password::source(rcfg, aws_profile)
        .await
        .map_err(|e| format!("failed to get password: {e}"))?;
    let dbclient = neverlight_pgtop_core::db::DbClient::new(rcfg, password)
        .map_err(|e| format!("failed to set up the connection: {e}"))?;
    let guards = dbclient.verify_session(&rcfg.limits).await.map_err(|e| {
        let e = e.as_ref();
        let why = neverlight_pgtop_core::credentials::credential_problem(e)
            .unwrap_or_else(|| neverlight_pgtop_core::db::describe(e));
        format!("{}: {why}", rcfg.name)
    })?;
    Ok((dbclient, guards))
}

async fn run_monitor_command(
    remote: &str,
    layout: Option<&str>,
    tick_rate: u64,
    aws_profile: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    // Use new simplified system
    use crate::app::App;

    let config = neverlight_pgtop_core::config::load_config()
        .map_err(|e| format!("failed to load config: {e}"))?;
    let Some(rcfg) = config.remotes.iter().find(|r| r.name == remote) else {
        return Err(format!("remote '{remote}' not found in config").into());
    };
    // The layout before the password and the connection: a typo in it is
    // reported without touching the server.
    let layout_name = layout.or(rcfg.layout.as_deref()).unwrap_or("default");
    let layout = layout::load(layout_name).map_err(|e| format!("layout: {e}"))?;
    let keys = keys::LayoutKeys::from_config(&config.layout_keys)?;
    let (dbclient, guards) = connect(rcfg, aws_profile).await?;

    let tick_rate = std::time::Duration::from_millis(tick_rate);
    let mut app = App::new(
        "neverlight-pgtop - simplified architecture",
        dbclient,
        rcfg,
        layout,
    );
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

/// neverlight-pgtop's command-line arguments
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
        /// The layout to show: a saved one (~/.config/neverlight-pgtop/layouts/<name>.json)
        /// or a built-in (default, minimal). Overrides the remote's `layout`.
        #[clap(long, add = ArgValueCandidates::new(completions::layouts))]
        layout: Option<String>,
        /// For an rds-iam remote: the AWS profile to sign with this run,
        /// instead of the remote's
        #[clap(long, add = ArgValueCandidates::new(completions::aws_profiles))]
        aws_profile: Option<String>,
    },
    /// Look for what will cause the next incident: every check once, a
    /// report, and an exit code (0 clean, 1 a finding at --fail-on or worse,
    /// 2 the hunt couldn't run or a check failed)
    Hunt {
        /// Name of the remote to use
        #[clap(add = ArgValueCandidates::new(completions::remotes))]
        remote: String,
        /// The report as JSON (its `schema` says which format)
        #[clap(long)]
        json: bool,
        /// The least severity that fails the hunt (exit 1)
        #[clap(long, value_enum, default_value_t = hunt::FailOn::High)]
        fail_on: hunt::FailOn,
        /// Count advice, not only facts, toward --fail-on
        #[clap(long)]
        fail_on_advice: bool,
        /// For an rds-iam remote: the AWS profile to sign with this run
        #[clap(long, add = ArgValueCandidates::new(completions::aws_profiles))]
        aws_profile: Option<String>,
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
    Add(Box<AddArgs>),
    /// List all remotes
    List,
    /// Remove a remote
    Remove {
        /// Name of the remote to remove
        #[clap(add = ArgValueCandidates::new(completions::remotes))]
        name: String,
    },
}

/// `remote add`'s arguments: boxed in `RemoteAction`, which they would
/// otherwise make large for its other variants.
#[derive(clap::Args, Debug)]
pub struct AddArgs {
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
    /// How neverlight-pgtop's session limits reach the server: auto (default:
    /// startup options, or SET where they're refused, as by RDS Proxy
    /// and pgbouncer), startup or set
    #[clap(long, default_value = "auto", add = ArgValueCandidates::new(completions::limits_vias))]
    limits_via: LimitsVia,
    /// Where the password comes from: keyring (default: PGPASSWORD if
    /// set, else the keyring, asked for once), env (PGPASSWORD),
    /// command (--password-command's output, run for each connection)
    /// or rds-iam (an IAM auth token; needs sslmode verify-full)
    #[clap(long, default_value = "keyring", add = ArgValueCandidates::new(completions::auths))]
    auth: String,
    /// For --auth command: a shell command that prints the password
    #[clap(long)]
    password_command: Option<String>,
    /// For --auth rds-iam: the AWS profile whose credentials sign the
    /// token (default: the default credential chain)
    #[clap(long, add = ArgValueCandidates::new(completions::aws_profiles))]
    aws_profile: Option<String>,
    /// For --auth rds-iam: the region to sign for (default: the RDS
    /// endpoint's, else the profile's)
    #[clap(long)]
    region: Option<String>,
    /// The host's memory (16GiB, 512MB), for `hunt`'s checks that weigh
    /// settings against it: SQL can't see it
    #[clap(long)]
    memory: Option<ByteSize>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // `COMPLETE=bash|zsh|fish neverlight-pgtop`: the shell's registration script, or on
    // Tab its candidates; either way this exits here (completions.rs).
    clap_complete::CompleteEnv::with_factory(Cli::command).complete();
    let cli = Cli::parse();
    match &cli.command {
        Commands::Monitor {
            remote,
            tick_rate,
            layout,
            aws_profile,
        } => {
            run_monitor_command(
                remote,
                layout.as_deref(),
                *tick_rate,
                aws_profile.as_deref(),
            )
            .await?
        }
        Commands::Hunt {
            remote,
            json,
            fail_on,
            fail_on_advice,
            aws_profile,
        } => {
            let options = hunt::Options {
                json: *json,
                fail_on: *fail_on,
                fail_on_advice: *fail_on_advice,
            };
            let code = hunt::run(remote, &options, aws_profile.as_deref()).await;
            std::process::exit(code);
        }
        Commands::Remote { action } => match action {
            RemoteAction::Add(args) => {
                let AddArgs {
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
                    aws_profile,
                    region,
                    memory,
                } = args.as_ref();
                let auth = Auth::from_flags(&AuthFlags {
                    kind: auth,
                    password_command: password_command.as_deref(),
                    aws_profile: aws_profile.as_deref(),
                    region: region.as_deref(),
                })?;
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
                    memory: memory.clone(),
                };
                add_remote(remote).map_err(|e| e.to_string())?;
            }
            RemoteAction::List => {
                let remotes = list_remotes().map_err(|e| e.to_string())?;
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
            RemoteAction::Remove { name } => remove_remote(name).map_err(|e| e.to_string())?,
        },
    }

    Ok(())
}
