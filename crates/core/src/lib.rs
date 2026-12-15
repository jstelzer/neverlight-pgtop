//! neverlight-pgtop-core: everything neverlight-pgtop does with a database, with no terminal UI.
//! Remotes and their config, credentials, and the database client. Frontends
//! hold UI state only.

pub mod auth;
pub mod cancel;
pub mod config;
pub mod connect;
pub mod credentials;
pub mod db;
pub mod hunt;
pub mod layout;
pub mod layout_edit;
pub mod link;
pub mod rates;
pub mod rds_iam;
pub mod runner;
pub mod scheduler;
mod session_client;
pub mod sessions;
pub mod size;
mod tls;
pub mod top_bar;
