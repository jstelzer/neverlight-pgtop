//! Connecting to the server under test, as neverlight-pgtop does and as a plain
//! superuser session for setting up conditions.

use neverlight_pgtop_core::config::{
    RemoteConfig, SessionLimits, SslMode, TimingConfig, TlsConfig,
};
use neverlight_pgtop_core::credentials::Password;
use neverlight_pgtop_core::db::DbClient;
use std::path::PathBuf;
use std::time::Duration;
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
        port: env("NEVERLIGHT_PGTOP_LIVE_PORT").parse().expect(NEEDS_DB),
        user: "postgres".to_string(),
        database: "postgres".to_string(),
        tls,
        limits,
        limits_via: neverlight_pgtop_core::config::LimitsVia::default(),
        auth: neverlight_pgtop_core::config::Auth::default(),
        timing: TimingConfig::default(),
        layout: None,
        memory: None,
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
        root_cert: Some(PathBuf::from(env("NEVERLIGHT_PGTOP_LIVE_CA"))),
    }
}

pub fn client(remote: &RemoteConfig) -> DbClient {
    DbClient::new(
        remote,
        Password::Fixed(env("NEVERLIGHT_PGTOP_LIVE_PASSWORD")),
    )
    .expect("pool")
}

pub fn sql_state(e: &tokio_postgres::Error) -> Option<&SqlState> {
    e.as_db_error().map(|db| db.code())
}

/// neverlight-pgtop's view of the server: a pooled client with the default limits.
pub fn neverlight_pgtop() -> DbClient {
    client(&remote(
        "localhost",
        mode(SslMode::Prefer),
        SessionLimits::default(),
    ))
}

/// A plain session with no neverlight-pgtop limits, for creating conditions: writes,
/// locks held as long as the test needs, VACUUM, PREPARE TRANSACTION.
pub async fn setup_session() -> tokio_postgres::Client {
    session_named("neverlight-pgtop-test-setup").await
}

/// A setup session on another database.
pub async fn session_on(database: &str) -> tokio_postgres::Client {
    let config = format!(
        "host=localhost port={} user=postgres password={} dbname={database} sslmode=disable \
         application_name=neverlight-pgtop-test-setup",
        env("NEVERLIGHT_PGTOP_LIVE_PORT"),
        env("NEVERLIGHT_PGTOP_LIVE_PASSWORD"),
    );
    let (client, connection) = tokio_postgres::connect(&config, tokio_postgres::NoTls)
        .await
        .expect("setup session");
    tokio::spawn(connection);
    client
}

/// A plain session like `setup_session`'s, under `application_name`.
pub async fn session_named(application_name: &str) -> tokio_postgres::Client {
    let config = format!(
        "host=localhost port={} user=postgres password={} dbname=postgres sslmode=disable \
         application_name={application_name}",
        env("NEVERLIGHT_PGTOP_LIVE_PORT"),
        env("NEVERLIGHT_PGTOP_LIVE_PASSWORD"),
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

pub async fn pid(session: &tokio_postgres::Client) -> i32 {
    session
        .query_one("SELECT pg_backend_pid()", &[])
        .await
        .expect("pid")
        .get(0)
}

/// Run `sql` on its own session in the background; it's expected to block.
pub async fn blocked(sql: String) -> (i32, tokio::task::JoinHandle<()>) {
    let session = setup_session().await;
    let pid = pid(&session).await;
    let task = tokio::spawn(async move {
        session
            .batch_execute(&sql)
            .await
            .expect("the blocked statement, once unblocked");
    });
    (pid, task)
}

/// Let blocked statements reach the lock queue.
pub async fn settle() {
    tokio::time::sleep(Duration::from_millis(400)).await;
}

/// Ask `check` every 200 ms until it returns something, for up to 15 s:
/// for what the server reports asynchronously (statistics, the archiver,
/// a standby). Panics naming `what` if it never does.
pub async fn eventually<T, F, Fut>(what: &str, mut check: F) -> T
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Option<T>>,
{
    for _ in 0..75 {
        if let Some(found) = check().await {
            return found;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    panic!("never saw {what}");
}
