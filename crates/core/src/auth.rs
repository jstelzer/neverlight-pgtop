//! Where a remote's password comes from (#65): the `auth` setting and the
//! flags that make one.

use crate::config::SslMode;
use serde::{Deserialize, Serialize};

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
    /// An RDS IAM auth token, signed with the AWS credentials of `profile`
    /// (the default chain without one) for `region` (else the endpoint's,
    /// else the profile's). Needs `sslmode=verify-full`.
    RdsIam {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        region: Option<String>,
    },
}

/// `remote add`'s auth flags, as given.
#[derive(Debug, Default)]
pub struct AuthFlags<'a> {
    pub kind: &'a str,
    pub password_command: Option<&'a str>,
    pub aws_profile: Option<&'a str>,
    pub region: Option<&'a str>,
}

impl Auth {
    /// The sources' names, as `--auth` takes them.
    pub const KINDS: [&'static str; 4] = ["keyring", "env", "command", "rds-iam"];

    /// The source the flags name: each flag only with the source it's for.
    pub fn from_flags(flags: &AuthFlags<'_>) -> Result<Auth, String> {
        let only = |allowed: &[&str]| -> Result<(), String> {
            let given = [
                (
                    "--password-command",
                    flags.password_command.is_some(),
                    "command",
                ),
                ("--aws-profile", flags.aws_profile.is_some(), "rds-iam"),
                ("--region", flags.region.is_some(), "rds-iam"),
            ];
            for (flag, set, kind) in given {
                if set && !allowed.contains(&kind) {
                    return Err(format!("{flag} goes with --auth {kind}"));
                }
            }
            Ok(())
        };
        match flags.kind {
            "keyring" => only(&[]).map(|()| Auth::Keyring),
            "env" => only(&[]).map(|()| Auth::Env),
            "command" => {
                only(&["command"])?;
                match flags.password_command {
                    Some(command) if !command.trim().is_empty() => Ok(Auth::Command {
                        command: command.to_string(),
                    }),
                    _ => Err("--auth command needs --password-command".to_string()),
                }
            }
            "rds-iam" => {
                only(&["rds-iam"])?;
                Ok(Auth::RdsIam {
                    profile: flags.aws_profile.map(str::to_string),
                    region: flags.region.map(str::to_string),
                })
            }
            other => Err(format!(
                "unknown auth '{other}': keyring, env, command or rds-iam"
            )),
        }
    }

    /// The source's name, as `--auth` takes it.
    pub fn kind(&self) -> &'static str {
        match self {
            Auth::Keyring => "keyring",
            Auth::Env => "env",
            Auth::Command { .. } => "command",
            Auth::RdsIam { .. } => "rds-iam",
        }
    }

    /// Whether this source can be used with `tls`: an IAM token is a
    /// credential good for 15 minutes, so it goes only to a server whose
    /// certificate was verified (`require` encrypts but would hand it to
    /// anyone in the middle).
    pub fn check(&self, tls: SslMode) -> Result<(), String> {
        match (self, tls) {
            (Auth::RdsIam { .. }, SslMode::VerifyFull) => Ok(()),
            (Auth::RdsIam { .. }, _) => Err(format!(
                "auth rds-iam needs sslmode verify-full, not {tls}: the token is a credential, \
                 so the server's certificate must be checked (RDS Proxy: the OS trust store; \
                 an RDS instance: --root-cert with the RDS CA bundle)"
            )),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;
