use pgtop_core::config::RemoteConfig;
use pgtop_core::credentials::{store_password, stored_password};
use rpassword::read_password;
use std::io::{self, Write};

/// The remote's stored password; when there isn't one, prompt on the
/// terminal and keep the answer in the keyring.
pub fn get_or_prompt_password(rcfg: &RemoteConfig) -> io::Result<String> {
    if let Some(password) = stored_password(rcfg)? {
        return Ok(password);
    }
    eprint!("Password for remote '{}': ", rcfg.name);
    io::stderr().flush()?;
    let password = read_password().map_err(|e| io::Error::other(format!("prompt error: {e}")))?;
    store_password(rcfg, &password)?;
    Ok(password)
}
