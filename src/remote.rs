use dirs_next::config_dir;
use keyring::Entry;
use rpassword::read_password;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

const CONFIG_FILE: &str = "pgtop/config.json";
const KEYRING_PREFIX: &str = "pgtop:";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub remotes: Vec<RemoteConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RemoteConfig {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: PasswordConfig,
    pub database: String,
    #[serde(default)]
    pub timing: TimingConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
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

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "backend")]
pub enum PasswordConfig {
    #[serde(rename = "keyring")]
    Keyring {
        keyring_service: String,
        keyring_name: String,
    },
    #[serde(rename = "plaintext")]
    Plaintext { value: String },
}

pub fn config_path() -> PathBuf {
    config_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join(CONFIG_FILE)
}

pub fn load_config() -> io::Result<Config> {
    let path = config_path();
    if !path.exists() {
        return Ok(Config {
            remotes: Vec::new(),
        });
    }
    let data = fs::read_to_string(path)?;
    let config = serde_json::from_str(&data)?;
    Ok(config)
}

pub fn save_config(config: &Config) -> io::Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(config)?;
    let mut file = fs::File::create(path)?;
    file.write_all(json.as_bytes())?;
    Ok(())
}

pub fn add_remote(new_remote: RemoteConfig) -> io::Result<()> {
    let mut config = load_config()?;
    // Overwrite if remote with same name exists
    config.remotes.retain(|r| r.name != new_remote.name);
    config.remotes.push(new_remote);
    save_config(&config)
}

pub fn remove_remote(name: &str) -> io::Result<()> {
    let mut config = load_config()?;
    // Find the remote to remove (if any)
    if let Some(to_remove) = config.remotes.iter().find(|r| r.name == name) {
        // If the password backend is keyring, remove from keyring
        if let PasswordConfig::Keyring {
            keyring_service,
            keyring_name,
        } = &to_remove.password
        {
            // Delete namespaced entry first
            let ns_name = format!("{}{}", KEYRING_PREFIX, keyring_name);
            if let Ok(entry) = Entry::new(keyring_service, &ns_name) {
                let _ = entry.delete_credential();
            }
            // Then legacy entry for backward compatibility
            if let Ok(entry) = Entry::new(keyring_service, keyring_name) {
                let _ = entry.delete_credential();
            }
        }
    }
    let before = config.remotes.len();
    config.remotes.retain(|r| r.name != name);
    if config.remotes.len() == before {
        // No remote removed
        return Err(io::Error::new(io::ErrorKind::NotFound, "Remote not found"));
    }
    save_config(&config)
}

pub fn list_remotes() -> io::Result<Vec<RemoteConfig>> {
    let config = load_config()?;
    Ok(config.remotes)
}

/// Attempts to retrieve the password for a remote, prompting and storing in keyring if not found.
pub fn get_or_prompt_password(rcfg: &RemoteConfig) -> io::Result<String> {
    match &rcfg.password {
        PasswordConfig::Plaintext { value } => Ok(value.clone()),
        PasswordConfig::Keyring {
            keyring_service,
            keyring_name,
        } => {
            // Prefer namespaced entry, fallback to legacy, then prompt and store namespaced.
            let ns_name = format!("{}{}", KEYRING_PREFIX, keyring_name);
            let ns_entry = Entry::new(keyring_service, &ns_name)
                .map_err(|e| io::Error::other(format!("keyring error: {e}")))?;

            match ns_entry.get_password() {
                Ok(password) => Ok(password),
                Err(_) => {
                    // Legacy lookup
                    match Entry::new(keyring_service, keyring_name)
                        .map_err(|e| io::Error::other(format!("keyring error: {e}")))?
                        .get_password()
                    {
                        Ok(password) => {
                            // Migrate to namespaced entry
                            let _ = ns_entry.set_password(&password);
                            Ok(password)
                        }
                        Err(_) => {
                            // Prompt and store in namespaced entry
                            eprint!("Password for remote '{}': ", rcfg.name);
                            io::stdout().flush()?;
                            let password = read_password()
                                .map_err(|e| io::Error::other(format!("prompt error: {e}")))?;
                            ns_entry
                                .set_password(&password)
                                .map_err(|e| io::Error::other(format!("keyring set error: {e}")))?;
                            Ok(password)
                        }
                    }
                }
            }
        }
    }
}
