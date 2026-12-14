//! Remotes: the databases pgtop knows how to reach, kept in config.json under
//! the user's config directory. The file holds no passwords (they live in the
//! keyring, or come from PGPASSWORD) and is private to its owner: the
//! directory 0700, the file 0600, written whole or not at all.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

const CONFIG_DIR: &str = "pgtop";
const CONFIG_FILE: &str = "config.json";

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct Config {
    pub remotes: Vec<RemoteConfig>,
    /// Layout mode's keys by action (`"split_below": "2"`), replacing the
    /// TUI's defaults one by one.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub layout_keys: BTreeMap<String, String>,
    /// Capture the mouse: click a pane to focus it, drag a border to resize.
    /// Off by default, since capturing it stops the terminal selecting text.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mouse: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct RemoteConfig {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub database: String,
    #[serde(default)]
    pub tls: TlsConfig,
    #[serde(default)]
    pub limits: SessionLimits,
    /// How the session limits reach the server (#64).
    #[serde(default)]
    pub limits_via: LimitsVia,
    /// Where the password comes from (#65).
    #[serde(default)]
    pub auth: Auth,
    #[serde(default)]
    pub timing: TimingConfig,
    /// The layout to start with (`crate::layout`) when `--layout` doesn't
    /// name one; the built-in default if neither does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
}

/// Where a remote's password comes from. Nothing a source returns is
/// written to the config, the keyring or a log, or shown in an error.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(tag = "source", rename_all = "kebab-case")]
pub enum Auth {
    /// `PGPASSWORD` if set, else the keyring's (asked for and kept there
    /// when it has none). Read once.
    #[default]
    Keyring,
    /// `PGPASSWORD`, which must be set. Read once.
    Env,
    /// A shell command's stdout (vault and the like), run for each new
    /// connection.
    Command { command: String },
}

impl Auth {
    /// The sources' names, as `--auth` takes them.
    pub const KINDS: [&'static str; 3] = ["keyring", "env", "command"];

    /// The source `--auth kind` names, with `--password-command`'s value.
    pub fn from_flags(kind: &str, command: Option<&str>) -> Result<Auth, String> {
        match (kind, command) {
            ("keyring", None) => Ok(Auth::Keyring),
            ("env", None) => Ok(Auth::Env),
            ("command", Some(command)) if !command.trim().is_empty() => Ok(Auth::Command {
                command: command.to_string(),
            }),
            ("command", _) => Err("--auth command needs --password-command".to_string()),
            ("keyring" | "env", Some(_)) => {
                Err("--password-command goes with --auth command".to_string())
            }
            (other, _) => Err(format!("unknown auth '{other}': keyring, env or command")),
        }
    }

    /// The source's name, as `--auth` takes it.
    pub fn kind(&self) -> &'static str {
        match self {
            Auth::Keyring => "keyring",
            Auth::Env => "env",
            Auth::Command { .. } => "command",
        }
    }
}

/// How a session's limits reach the server. Either way `verify_session`
/// refuses a session that doesn't report them in effect.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum LimitsVia {
    /// The startup packet, unless the server refuses startup options (RDS
    /// Proxy, pgbouncer): then `SET` on every connection from then on.
    #[default]
    Auto,
    /// The startup packet's `options`: in force from the first statement.
    Startup,
    /// `SET` on each new connection, before it's used.
    Set,
}

impl LimitsVia {
    const NAMES: [(LimitsVia, &'static str); 3] = [
        (LimitsVia::Auto, "auto"),
        (LimitsVia::Startup, "startup"),
        (LimitsVia::Set, "set"),
    ];

    /// Every value's name, as `--limits-via` takes it.
    pub fn names() -> impl Iterator<Item = &'static str> {
        Self::NAMES.iter().map(|(_, name)| *name)
    }
}

impl std::fmt::Display for LimitsVia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Some((_, name)) = Self::NAMES.iter().find(|(via, _)| via == self) else {
            return Err(std::fmt::Error);
        };
        f.write_str(name)
    }
}

impl std::str::FromStr for LimitsVia {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((via, _)) = Self::NAMES.iter().find(|(_, name)| *name == s) else {
            return Err(format!("unknown limits_via '{s}': auto, startup or set"));
        };
        Ok(*via)
    }
}

/// How the connection is encrypted, with libpq's `sslmode` names.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SslMode {
    /// Plaintext.
    Disable,
    /// TLS when the server offers it, plaintext when it doesn't. The
    /// certificate isn't verified.
    #[default]
    Prefer,
    /// TLS or no connection. The certificate isn't verified.
    Require,
    /// TLS or no connection, with the certificate chain verified against
    /// the OS trust store (or `root_cert`) and its name against the host.
    VerifyFull,
}

impl SslMode {
    const NAMES: [(SslMode, &'static str); 4] = [
        (SslMode::Disable, "disable"),
        (SslMode::Prefer, "prefer"),
        (SslMode::Require, "require"),
        (SslMode::VerifyFull, "verify-full"),
    ];
}

impl SslMode {
    /// Every mode's name, as `--sslmode` takes it.
    pub fn names() -> impl Iterator<Item = &'static str> {
        Self::NAMES.iter().map(|(_, name)| *name)
    }
}

impl std::fmt::Display for SslMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Some((_, name)) = Self::NAMES.iter().find(|(mode, _)| mode == self) else {
            return Err(std::fmt::Error);
        };
        f.write_str(name)
    }
}

impl std::str::FromStr for SslMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((mode, _)) = Self::NAMES.iter().find(|(_, name)| *name == s) else {
            return Err(format!(
                "unknown sslmode '{s}': disable, prefer, require or verify-full"
            ));
        };
        Ok(*mode)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
pub struct TlsConfig {
    #[serde(default)]
    pub mode: SslMode,
    /// A PEM bundle of the CAs to trust instead of the OS store, for
    /// verify-full against a private CA (an RDS bundle, say).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root_cert: Option<PathBuf>,
}

/// What pgtop's monitoring sessions may cost the server. Applied in the
/// startup packet of every connection, so the server enforces them.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(default)]
pub struct SessionLimits {
    /// statement_timeout: the longest any one monitoring query may run.
    pub statement_timeout_ms: u32,
    /// lock_timeout: how long a query may wait for a lock (catalog reads
    /// can queue behind DDL).
    pub lock_timeout_ms: u32,
    /// idle_in_transaction_session_timeout: pgtop never leaves a
    /// transaction open; if it somehow does, the server ends it.
    pub idle_in_transaction_ms: u32,
    /// Connections pgtop holds at most.
    pub pool_size: usize,
    /// Queries pgtop runs on the server at once (the scheduler's budget),
    /// at most `pool_size`. One by default: panes take turns.
    pub concurrent_queries: usize,
    /// How long a query waits for a pooled connection, or for a new one to
    /// connect, before giving up.
    pub connect_timeout_ms: u32,
}

impl Default for SessionLimits {
    fn default() -> Self {
        Self {
            statement_timeout_ms: 10_000,
            lock_timeout_ms: 1_000,
            idle_in_transaction_ms: 10_000,
            pool_size: 4,
            concurrent_queries: 1,
            connect_timeout_ms: 5_000,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct TimingConfig {
    /// Query refresh interval in seconds
    pub query_refresh_seconds: u32,
    /// Stats refresh interval in seconds
    pub stats_refresh_seconds: u32,
}

impl Default for TimingConfig {
    fn default() -> Self {
        Self {
            query_refresh_seconds: 5,
            stats_refresh_seconds: 15,
        }
    }
}

/// `~/.config/pgtop/config.json` on every platform, or under
/// `$XDG_CONFIG_HOME` when that is set. No home directory is an error, not a
/// fallback to somewhere shared like /tmp.
pub fn config_path() -> io::Result<PathBuf> {
    let Some(dir) = config_dir(std::env::var_os("XDG_CONFIG_HOME"), dirs::home_dir()) else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no config directory for this user (is HOME set?)",
        ));
    };
    Ok(dir.join(CONFIG_DIR).join(CONFIG_FILE))
}

/// The directory pgtop's config file is in.
pub(crate) fn pgtop_dir() -> io::Result<PathBuf> {
    let path = config_path()?;
    let Some(dir) = path.parent() else {
        return Err(io::Error::other("config path has no directory"));
    };
    Ok(dir.to_path_buf())
}

/// The base config directory: `$XDG_CONFIG_HOME` if it is an absolute path
/// (the XDG spec says to ignore a relative one), else `<home>/.config`. Not
/// `dirs::config_dir()`, which on macOS is `~/Library/Application Support`:
/// pgtop is a terminal tool and keeps its config where terminal tools do.
pub fn config_dir(xdg_config_home: Option<OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    let xdg = xdg_config_home
        .map(PathBuf::from)
        .filter(|p| p.is_absolute());
    xdg.or_else(|| home.map(|h| h.join(".config")))
}

pub fn load_config() -> io::Result<Config> {
    load_config_from(&config_path()?)
}

pub fn save_config(config: &Config) -> io::Result<()> {
    save_config_to(&config_path()?, config)
}

/// Read the config at `path`; none yet is an empty one. A remote saved by an
/// older pgtop may carry a `password` entry, possibly a plaintext password:
/// it's dropped, and the file rewritten without it.
pub fn load_config_from(path: &Path) -> io::Result<Config> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let mut value: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let scrubbed = drop_legacy_passwords(&mut value);
    let config: Config = serde_json::from_value(value)?;
    if scrubbed {
        save_config_to(path, &config)?;
    }
    Ok(config)
}

/// Remove every remote's `password` entry. True if there was one.
fn drop_legacy_passwords(value: &mut serde_json::Value) -> bool {
    let Some(remotes) = value.get_mut("remotes").and_then(|r| r.as_array_mut()) else {
        return false;
    };
    let mut dropped = false;
    for remote in remotes {
        if let Some(fields) = remote.as_object_mut() {
            dropped |= fields.remove("password").is_some();
        }
    }
    dropped
}

/// Write `config` to `path`, private to its owner (`write_private`).
pub fn save_config_to(path: &Path, config: &Config) -> io::Result<()> {
    write_private(path, &serde_json::to_string_pretty(config)?)
}

/// Write `contents` to `path`: the directory made 0700 if new, the file
/// 0600, written to a temporary file in the same directory and renamed over
/// the old one, so a crash leaves the old file or the new one, never half
/// of either. An existing directory or file that's more open gets tightened.
pub(crate) fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    let Some(dir) = path.parent() else {
        return Err(io::Error::other(format!(
            "{}: no parent directory",
            path.display()
        )));
    };
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;

    let Some(name) = path.file_name() else {
        return Err(io::Error::other(format!(
            "{}: no file name",
            path.display()
        )));
    };
    let tmp = dir.join(format!(
        ".{}.{}.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));
    let write = || -> io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    };
    write().inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

pub fn add_remote(new_remote: RemoteConfig) -> io::Result<()> {
    let mut config = load_config()?;
    config.remotes.retain(|r| r.name != new_remote.name);
    config.remotes.push(new_remote);
    save_config(&config)
}

pub fn remove_remote(name: &str) -> io::Result<()> {
    let mut config = load_config()?;
    let Some(to_remove) = config.remotes.iter().find(|r| r.name == name) else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Remote not found"));
    };
    crate::credentials::delete_password(to_remove)?;
    config.remotes.retain(|r| r.name != name);
    save_config(&config)
}

/// The names of the remotes in the config at `path`, read and nothing else:
/// unlike `load_config_from`, a legacy password entry isn't scrubbed, so
/// this never writes. Shell completion runs it on every Tab. No config is
/// no names; one that doesn't parse is an error.
pub fn remote_names_in(path: &Path) -> io::Result<Vec<String>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let remotes = value.get("remotes").and_then(|r| r.as_array());
    Ok(remotes
        .into_iter()
        .flatten()
        .filter_map(|r| r.get("name")?.as_str().map(str::to_string))
        .collect())
}

pub fn list_remotes() -> io::Result<Vec<RemoteConfig>> {
    Ok(load_config()?.remotes)
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
