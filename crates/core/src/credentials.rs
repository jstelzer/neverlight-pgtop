//! Remote passwords. PGPASSWORD wins when it's set; otherwise the password
//! is the one in the platform keyring under the remote's name. Nothing is
//! ever written to the config file. Asking the user for a password is the
//! frontend's job; this module only reads, writes and deletes.

use crate::config::RemoteConfig;
use keyring_core::Entry;
use std::io;
use std::sync::LazyLock;

const KEYRING_SERVICE: &str = "pgtop";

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
    Entry::new(KEYRING_SERVICE, &format!("pgtop:{}", rcfg.name)).map_err(keyring_error)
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
