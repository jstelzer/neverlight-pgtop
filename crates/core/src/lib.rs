//! pgtop-core: everything pgtop does with a database, with no terminal UI.
//! Remotes and their config, credentials, and the database client. Frontends
//! hold UI state only.

pub mod config;
pub mod credentials;
pub mod db;
pub mod scheduler;
mod tls;
