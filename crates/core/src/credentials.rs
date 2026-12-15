//! Remote passwords, from the remote's `auth` source (#65). For the
//! keyring: PGPASSWORD wins when it's set; otherwise the password is the
//! one in the platform keyring under the remote's name. Asking the user for
//! one is the frontend's job; this module only reads, writes and deletes.
//! A `Password` is what the pool asks on each new connection. Nothing a
//! source returns is written to the config, the keyring or a log, or shown
//! in an error.

use crate::config::RemoteConfig;
use crate::rds_iam::IamTokens;
use keyring_core::Entry;
use std::fmt;
use std::io;
use std::process::Stdio;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

const KEYRING_SERVICE: &str = "neverlight-pgtop";

/// The platform's credential store, set as keyring-core's default once:
/// Keychain on macOS, the Secret Service elsewhere on unix.
static STORE: LazyLock<keyring_core::Result<()>> = LazyLock::new(|| {
    #[cfg(target_os = "macos")]
    let store = apple_native_keyring_store::keychain::Store::new()?;
    #[cfg(all(unix, not(target_os = "macos")))]
    let store = zbus_secret_service_keyring_store::Store::new()?;
    keyring_core::set_default_store(store);
    Ok(())
});

fn keyring_error(e: keyring_core::Error) -> io::Error {
    io::Error::other(format!("keyring error: {e}"))
}

fn entry(rcfg: &RemoteConfig) -> io::Result<Entry> {
    if let Err(e) = &*STORE {
        return Err(io::Error::other(format!("no credential store: {e}")));
    }
    Entry::new(KEYRING_SERVICE, &format!("neverlight-pgtop:{}", rcfg.name)).map_err(keyring_error)
}

/// The remote's password: PGPASSWORD if set, else the keyring's, else
/// `None` (the frontend asks, then calls [`store_password`]).
pub fn password(rcfg: &RemoteConfig) -> io::Result<Option<String>> {
    if let Ok(password) = std::env::var("PGPASSWORD") {
        return Ok(Some(password));
    }
    match entry(rcfg)?.get_password() {
        Ok(password) => Ok(Some(password)),
        Err(keyring_core::Error::NoEntry) => Ok(None),
        Err(e) => Err(keyring_error(e)),
    }
}

/// Keep a remote's password in the keyring.
pub fn store_password(rcfg: &RemoteConfig, password: &str) -> io::Result<()> {
    entry(rcfg)?.set_password(password).map_err(keyring_error)
}

/// Forget a remote's password. Nothing stored is not an error.
pub fn delete_password(rcfg: &RemoteConfig) -> io::Result<()> {
    match entry(rcfg)?.delete_credential() {
        Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
        Err(e) => Err(keyring_error(e)),
    }
}

/// `PGPASSWORD`, for `auth = env`: an error when it isn't set.
pub fn env_password() -> io::Result<String> {
    std::env::var("PGPASSWORD")
        .map_err(|_| io::Error::other("auth is env, but PGPASSWORD isn't set (or isn't UTF-8)"))
}

/// What the pool asks for a password each time it opens a connection.
#[derive(Clone)]
pub enum Password {
    /// Read once (keyring, PGPASSWORD).
    Fixed(String),
    /// A shell command run for each connection; its stdout, less one
    /// trailing newline, is the password.
    Command(String),
    /// An RDS IAM token, reused while it's fresh.
    RdsIam(Arc<IamTokens>),
}

/// Never the password itself.
impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Password::Fixed(_) => f.write_str("Password::Fixed(..)"),
            Password::Command(command) => write!(f, "Password::Command({command:?})"),
            Password::RdsIam(tokens) => write!(f, "Password::RdsIam({:?})", tokens.target()),
        }
    }
}

/// Why no password: never holds the password or a command's stdout.
#[derive(Debug)]
pub struct CredentialError(String);

impl CredentialError {
    pub fn new(message: impl Into<String>) -> Self {
        CredentialError(message.into())
    }
}

impl fmt::Display for CredentialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CredentialError {}

/// The credential failure behind `e`, if that's what it is: its own
/// message, without the pool's wrapping (for a frontend to show whole).
pub fn credential_problem(e: &(dyn std::error::Error + 'static)) -> Option<String> {
    let mut error = Some(e);
    while let Some(current) = error {
        if let Some(found) = current.downcast_ref::<CredentialError>() {
            return Some(found.to_string());
        }
        error = current.source();
    }
    None
}

/// The most of a failed command's stderr an error shows.
const STDERR_SHOWN: usize = 500;

impl Password {
    /// The password for one new connection, waiting at most `timeout` for a
    /// command (which is killed if it runs over).
    pub async fn get(&self, timeout: Duration) -> Result<String, CredentialError> {
        let command = match self {
            Password::Fixed(password) => return Ok(password.clone()),
            Password::Command(command) => command,
            Password::RdsIam(tokens) => {
                return match tokio::time::timeout(timeout, tokens.token()).await {
                    Ok(token) => token,
                    Err(_) => Err(CredentialError(format!(
                        "no RDS IAM token within {} ms (AWS credentials slow to load?)",
                        timeout.as_millis()
                    ))),
                };
            }
        };
        let child = tokio::process::Command::new("sh")
            .arg("-c")
            .arg(command)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .output();
        let output = match tokio::time::timeout(timeout, child).await {
            Ok(Ok(output)) => output,
            Ok(Err(e)) => {
                return Err(CredentialError(format!(
                    "password_command didn't start: {e}"
                )));
            }
            Err(_) => {
                return Err(CredentialError(format!(
                    "password_command didn't finish within {} ms",
                    timeout.as_millis()
                )));
            }
        };
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stderr = stderr.trim();
            let shown: String = stderr.chars().take(STDERR_SHOWN).collect();
            let more = if shown.len() < stderr.len() {
                " ..."
            } else {
                ""
            };
            return Err(CredentialError(format!(
                "password_command failed ({}): {shown}{more}",
                output.status
            )));
        }
        let Ok(mut password) = String::from_utf8(output.stdout) else {
            return Err(CredentialError(
                "password_command printed something that isn't UTF-8".into(),
            ));
        };
        if password.ends_with('\n') {
            password.pop();
            if password.ends_with('\r') {
                password.pop();
            }
        }
        if password.is_empty() {
            return Err(CredentialError(
                "password_command printed no password".into(),
            ));
        }
        Ok(password)
    }
}

#[cfg(test)]
#[path = "credentials_tests.rs"]
mod tests;
