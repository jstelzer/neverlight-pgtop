use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::{PathBuf};
use dirs_next::config_dir;

const CONFIG_FILE: &str = "pgtop/config.json";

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
    Plaintext {
        value: String,
    },
}

pub fn config_path() -> PathBuf {
    config_dir().unwrap_or_else(|| PathBuf::from("/tmp")).join(CONFIG_FILE)
}

pub fn load_config() -> io::Result<Config> {
    let path = config_path();
    if !path.exists() {
        return Ok(Config { remotes: Vec::new() });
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
