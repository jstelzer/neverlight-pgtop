//! Remote passwords: where they're kept and how they're found. Asking the
//! user for one is the frontend's job; this module only reads and writes.

use crate::config::{PasswordConfig, RemoteConfig, KEYRING_PREFIX};
use keyring::Entry;
use std::io;

fn keyring_error(e: keyring::Error) -> io::Error {
    io::Error::other(format!("keyring error: {e}"))
}

/// The stored password for a remote, or `None` when there isn't one yet.
/// A password under the legacy (un-namespaced) keyring name is moved to the
/// namespaced one on the way out.
pub fn stored_password(rcfg: &RemoteConfig) -> io::Result<Option<String>> {
    let (keyring_service, keyring_name) = match &rcfg.password {
        PasswordConfig::Plaintext { value } => return Ok(Some(value.clone())),
        PasswordConfig::Keyring {
            keyring_service,
            keyring_name,
        } => (keyring_service, keyring_name),
    };
    let ns_entry = Entry::new(keyring_service, &format!("{KEYRING_PREFIX}{keyring_name}"))
        .map_err(keyring_error)?;
    if let Ok(password) = ns_entry.get_password() {
        return Ok(Some(password));
    }
    let Ok(password) = Entry::new(keyring_service, keyring_name)
        .map_err(keyring_error)?
        .get_password()
    else {
        return Ok(None);
    };
    ns_entry.set_password(&password).map_err(keyring_error)?;
    Ok(Some(password))
}

/// Keep a password for a keyring-backed remote. A plaintext remote has
/// nowhere to keep one, so that's an error.
pub fn store_password(rcfg: &RemoteConfig, password: &str) -> io::Result<()> {
    let PasswordConfig::Keyring {
        keyring_service,
        keyring_name,
    } = &rcfg.password
    else {
        return Err(io::Error::other(format!(
            "remote '{}' doesn't keep its password in the keyring",
            rcfg.name
        )));
    };
    Entry::new(keyring_service, &format!("{KEYRING_PREFIX}{keyring_name}"))
        .map_err(keyring_error)?
        .set_password(password)
        .map_err(keyring_error)
}
