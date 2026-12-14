//! Connecting to the server under test, as pgtop does and as a plain
//! superuser session for setting up conditions.

use pgtop_core::config::{RemoteConfig, SessionLimits, SslMode, TimingConfig, TlsConfig};
use pgtop_core::db::DbClient;
use std::path::PathBuf;
use tokio_postgres::error::SqlState;

pub const NEEDS_DB: &str = "set by `just test-live`";

pub fn env(name: &str) -> String {
    std::env::var(name)
        .unwrap_or_else(|_| panic!("{name} unset: run these with `just test-live <pg>`"))
}

pub fn remote(host: &str, tls: TlsConfig, limits: SessionLimits) -> RemoteConfig {
    RemoteConfig {
        name: "live".to_string(),
        host: host.to_string(),
        port: env("PGTOP_LIVE_PORT").parse().expect(NEEDS_DB),
        user: "postgres".to_string(),
        database: "postgres".to_string(),
        tls,
        limits,
        timing: TimingConfig::default(),
    }
}

pub fn mode(mode: SslMode) -> TlsConfig {
    TlsConfig {
        mode,
        root_cert: None,
    }
}

pub fn test_ca() -> TlsConfig {
    TlsConfig {
        mode: SslMode::VerifyFull,
        root_cert: Some(PathBuf::from(env("PGTOP_LIVE_CA"))),
    }
}

pub fn client(remote: &RemoteConfig) -> DbClient {
    DbClient::new(remote, &env("PGTOP_LIVE_PASSWORD")).expect("pool")
}

pub fn sql_state(e: &tokio_postgres::Error) -> Option<&SqlState> {
    e.as_db_error().map(|db| db.code())
}

/// pgtop's view of the server: a pooled client with the default limits.
pub fn pgtop() -> DbClient {
    client(&remote(
        "localhost",
        mode(SslMode::Prefer),
        SessionLimits::default(),
    ))
}

/// A plain session with no pgtop limits, for creating conditions: writes,
/// locks held as long as the test needs, VACUUM, PREPARE TRANSACTION.
pub async fn setup_session() -> tokio_postgres::Client {
    let config = format!(
        "host=localhost port={} user=postgres password={} dbname=postgres sslmode=disable \
         application_name=pgtop-test-setup",
        env("PGTOP_LIVE_PORT"),
        env("PGTOP_LIVE_PASSWORD"),
    );
    let (client, connection) = tokio_postgres::connect(&config, tokio_postgres::NoTls)
        .await
        .expect("setup session");
    tokio::spawn(connection);
    client
}

/// A unique name for this test's objects, so tests running at once don't
/// share them.
pub fn unique(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    format!(
        "{prefix}_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}
