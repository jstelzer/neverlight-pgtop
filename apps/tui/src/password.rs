use neverlight_pgtop_core::config::{Auth, RemoteConfig};
use neverlight_pgtop_core::credentials::{Password, env_password, password, store_password};
use neverlight_pgtop_core::rds_iam::IamTokens;
use rpassword::read_password;
use std::io::{self, Write};
use std::sync::Arc;

/// What the pool asks for a password on each connection, from the
/// remote's `auth`: only the keyring may prompt. `aws_profile` replaces an
/// rds-iam remote's profile for this run.
pub async fn source(rcfg: &RemoteConfig, aws_profile: Option<&str>) -> io::Result<Password> {
    if aws_profile.is_some() && !matches!(rcfg.auth, Auth::RdsIam { .. }) {
        return Err(io::Error::other(format!(
            "--aws-profile is for rds-iam remotes; '{}' is {}",
            rcfg.name,
            rcfg.auth.kind()
        )));
    }
    Ok(match &rcfg.auth {
        Auth::Keyring => Password::Fixed(get_or_prompt_password(rcfg)?),
        Auth::Env => Password::Fixed(env_password()?),
        Auth::Command { command } => Password::Command(command.clone()),
        Auth::RdsIam { profile, region } => {
            let profile = aws_profile.or(profile.as_deref());
            let tokens = IamTokens::load(
                &rcfg.host,
                rcfg.port,
                &rcfg.user,
                profile,
                region.as_deref(),
            )
            .await
            .map_err(io::Error::other)?;
            Password::RdsIam(Arc::new(tokens))
        }
    })
}

/// The remote's password (PGPASSWORD, else the keyring's); when there isn't
/// one, prompt on the terminal and keep the answer in the keyring.
pub fn get_or_prompt_password(rcfg: &RemoteConfig) -> io::Result<String> {
    if let Some(known) = password(rcfg)? {
        return Ok(known);
    }
    eprint!("Password for remote '{}': ", rcfg.name);
    io::stderr().flush()?;
    let password = read_password().map_err(|e| io::Error::other(format!("prompt error: {e}")))?;
    store_password(rcfg, &password)?;
    Ok(password)
}
