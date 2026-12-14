use pgtop_core::config::{Auth, RemoteConfig};
use pgtop_core::credentials::{Password, env_password, password, store_password};
use rpassword::read_password;
use std::io::{self, Write};

/// What the pool asks for a password on each connection, from the
/// remote's `auth`: only the keyring may prompt.
pub fn source(rcfg: &RemoteConfig) -> io::Result<Password> {
    Ok(match &rcfg.auth {
        Auth::Keyring => Password::Fixed(get_or_prompt_password(rcfg)?),
        Auth::Env => Password::Fixed(env_password()?),
        Auth::Command { command } => Password::Command(command.clone()),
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
