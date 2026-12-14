//! Remote passwords: where they're kept and how they're found. Asking the
//! user for one is the frontend's job; this module only reads, writes and
//! deletes.

use crate::config::{KEYRING_PREFIX, PasswordConfig, RemoteConfig};
use keyring_core::Entry;
use std::io;
use std::sync::LazyLock;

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

fn entry(service: &str, name: &str) -> io::Result<Entry> {
    if let Err(e) = &*STORE {
        return Err(io::Error::other(format!("no credential store: {e}")));
    }
    Entry::new(service, name).map_err(keyring_error)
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
    let ns_entry = entry(keyring_service, &format!("{KEYRING_PREFIX}{keyring_name}"))?;
    if let Ok(password) = ns_entry.get_password() {
        return Ok(Some(password));
    }
    let Ok(password) = entry(keyring_service, keyring_name)?.get_password() else {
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
    entry(keyring_service, &format!("{KEYRING_PREFIX}{keyring_name}"))?
        .set_password(password)
        .map_err(keyring_error)
}

/// Forget a keyring-backed remote's password, under both the namespaced
/// and the legacy name. Nothing stored is not an error.
pub fn delete_password(rcfg: &RemoteConfig) -> io::Result<()> {
    let PasswordConfig::Keyring {
        keyring_service,
        keyring_name,
    } = &rcfg.password
    else {
        return Ok(());
    };
    for name in [
        format!("{KEYRING_PREFIX}{keyring_name}"),
        keyring_name.clone(),
    ] {
        match entry(keyring_service, &name)?.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => {}
            Err(e) => return Err(keyring_error(e)),
        }
    }
    Ok(())
}
