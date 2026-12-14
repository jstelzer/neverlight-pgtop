//! The guarantees pgtop makes to the server it watches, checked against a
//! real one: `just test-live 17` (or 18) starts a throwaway Postgres with
//! TLS and runs these. Plain `cargo test` skips them.
//!
//! The SQL here is the test's, aimed at the session to see what the server
//! allows; pgtop's own queries live in queries/*.sql.

use pgtop_core::config::{RemoteConfig, SessionLimits, SslMode, TimingConfig, TlsConfig};
use pgtop_core::db::DbClient;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tokio_postgres::error::SqlState;

const NEEDS_DB: &str = "set by `just test-live`";

fn env(name: &str) -> String {
    std::env::var(name)
        .unwrap_or_else(|_| panic!("{name} unset: run these with `just test-live <pg>`"))
}

fn remote(host: &str, tls: TlsConfig, limits: SessionLimits) -> RemoteConfig {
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

fn mode(mode: SslMode) -> TlsConfig {
    TlsConfig {
        mode,
        root_cert: None,
    }
}

fn test_ca() -> TlsConfig {
    TlsConfig {
        mode: SslMode::VerifyFull,
        root_cert: Some(PathBuf::from(env("PGTOP_LIVE_CA"))),
    }
}

fn client(remote: &RemoteConfig) -> DbClient {
    DbClient::new(remote, &env("PGTOP_LIVE_PASSWORD")).expect("pool")
}

fn sql_state(e: &tokio_postgres::Error) -> Option<&SqlState> {
    e.as_db_error().map(|db| db.code())
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn server_version_is_the_one_under_test() {
    let db = client(&remote(
        "localhost",
        mode(SslMode::Prefer),
        SessionLimits::default(),
    ));
    let conn = db.pool.get().await.expect("connect");
    let row = conn
        .query_one("SHOW server_version_num", &[])
        .await
        .expect("version");
    let version: String = row.get(0);
    assert!(
        version.starts_with(&env("PGTOP_LIVE_VERSION")),
        "server_version_num {version}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn session_carries_its_limits() {
    let db = client(&remote(
        "localhost",
        mode(SslMode::Prefer),
        SessionLimits::default(),
    ));
    let guards = db
        .verify_session(&SessionLimits::default())
        .await
        .expect("limits applied");
    assert_eq!(guards.application_name, "pgtop");
    assert_eq!(guards.read_only, "on");
    assert_eq!(guards.statement_timeout, "10s");
    assert_eq!(guards.lock_timeout, "1s");
    assert_eq!(guards.idle_in_transaction_timeout, "10s");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn session_refuses_writes() {
    // default_transaction_read_only: a write outside an explicit
    // BEGIN READ WRITE fails. pgtop never opens one; a role without write
    // privileges is what makes it absolute (docs/architecture.md).
    let db = client(&remote(
        "localhost",
        mode(SslMode::Prefer),
        SessionLimits::default(),
    ));
    let conn = db.pool.get().await.expect("connect");
    let Err(e) = conn
        .batch_execute("CREATE TABLE pgtop_must_not_exist (id int)")
        .await
    else {
        panic!("the server accepted a write");
    };
    assert_eq!(
        sql_state(&e),
        Some(&SqlState::READ_ONLY_SQL_TRANSACTION),
        "{e}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn statement_timeout_ends_a_slow_query() {
    let limits = SessionLimits {
        statement_timeout_ms: 300,
        ..SessionLimits::default()
    };
    let db = client(&remote("localhost", mode(SslMode::Prefer), limits));
    let conn = db.pool.get().await.expect("connect");
    let started = Instant::now();
    let Err(e) = conn.batch_execute("SELECT pg_sleep(5)").await else {
        panic!("pg_sleep(5) ran to completion under a 300 ms statement_timeout");
    };
    assert_eq!(sql_state(&e), Some(&SqlState::QUERY_CANCELED), "{e}");
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "took {:?}",
        started.elapsed()
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn pool_holds_at_most_pool_size_connections() {
    let limits = SessionLimits {
        pool_size: 2,
        connect_timeout_ms: 500,
        ..SessionLimits::default()
    };
    let db = client(&remote("localhost", mode(SslMode::Prefer), limits));
    let first = db.pool.get().await.expect("first");
    let second = db.pool.get().await.expect("second");
    let started = Instant::now();
    assert!(
        db.pool.get().await.is_err(),
        "a third connection past pool_size 2"
    );
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "waited {:?}",
        started.elapsed()
    );
    drop((first, second));
}

async fn tls_in_use(remote: &RemoteConfig) -> Result<bool, String> {
    let guards = client(remote)
        .verify_session(&remote.limits)
        .await
        .map_err(|e| e.to_string())?;
    Ok(guards.ssl)
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn sslmodes_mean_what_libpq_means() {
    let limits = SessionLimits::default();
    let ok = |r: Result<bool, String>| r.unwrap_or_else(|e| panic!("didn't connect: {e}"));

    assert!(
        !ok(tls_in_use(&remote("localhost", mode(SslMode::Disable), limits)).await),
        "disable"
    );
    assert!(
        ok(tls_in_use(&remote("localhost", mode(SslMode::Prefer), limits)).await),
        "prefer"
    );
    assert!(
        ok(tls_in_use(&remote("localhost", mode(SslMode::Require), limits)).await),
        "require"
    );
    assert!(
        ok(tls_in_use(&remote("localhost", test_ca(), limits)).await),
        "verify-full, the CA"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn verify_full_refuses_an_untrusted_certificate() {
    let limits = SessionLimits::default();
    // The test CA isn't in the OS trust store.
    let untrusted = tls_in_use(&remote("localhost", mode(SslMode::VerifyFull), limits)).await;
    assert!(
        untrusted.is_err(),
        "verify-full trusted a private CA's certificate"
    );
    // The certificate is for localhost, not 127.0.0.1.
    let wrong_name = tls_in_use(&remote("127.0.0.1", test_ca(), limits)).await;
    assert!(
        wrong_name.is_err(),
        "verify-full accepted a certificate for another name"
    );
}

/// Give the server what pgtop exists to show: a session idle in a
/// transaction holding a lock, another blocked on it, and a slow query.
/// SHARE blocks the waiter's EXCLUSIVE but not reads, so pgtop's size
/// queries aren't held up (ACCESS EXCLUSIVE would stop them at
/// lock_timeout, as it should). The holder lets go after 3 s.
async fn make_busy() -> (DbClient, Vec<tokio::task::JoinHandle<()>>) {
    let limits = SessionLimits {
        statement_timeout_ms: 30_000,
        lock_timeout_ms: 30_000,
        pool_size: 4,
        ..SessionLimits::default()
    };
    let busy = client(&remote("localhost", mode(SslMode::Prefer), limits));
    let setup = busy.pool.get().await.expect("connect");
    setup
        .batch_execute("BEGIN READ WRITE; CREATE TABLE IF NOT EXISTS pgtop_busy (id int); COMMIT")
        .await
        .expect("create pgtop_busy");
    setup
        .batch_execute("BEGIN READ WRITE; LOCK TABLE pgtop_busy IN SHARE MODE")
        .await
        .expect("hold the lock");
    let mut tasks = vec![tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(3)).await;
        drop(setup);
    })];
    for load in [
        "BEGIN READ WRITE; LOCK TABLE pgtop_busy IN EXCLUSIVE MODE; COMMIT",
        "SELECT pg_sleep(2)",
    ] {
        let conn = busy.pool.get().await.expect("connect");
        tasks.push(tokio::spawn(async move {
            let _ = conn.batch_execute(load).await;
        }));
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    (busy, tasks)
}

/// Every query pgtop runs, through its generated row type, on a busy server.
/// A column whose type or nullability differs between versions, or that's
/// NULL for some kind of backend, fails here.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn every_query_runs_and_decodes() {
    let db = client(&remote(
        "localhost",
        mode(SslMode::Prefer),
        SessionLimits::default(),
    ));
    let _busy = make_busy().await;
    let mut ran = Vec::new();
    let mut failed = Vec::new();
    macro_rules! run {
        ($($method:ident),* $(,)?) => {$(
            ran.push(stringify!($method));
            if let Err(e) = db.$method().await {
                failed.push(format!("{}: {e:?}", stringify!($method)));
            }
        )*};
    }
    run!(
        long_running_transactions,
        active_connections,
        database_sizes,
        high_io_tables,
        idle_in_transaction,
        lock_info,
        slow_queries,
        table_bloat,
        temp_file_usage,
        auto_vacuum_stats,
        checkpoint_stats_pg17,
        index_bloat,
        toast_stats,
        top_bar_info,
        config_check,
        schema_by_size,
        blocking_chains,
        largest_tables,
        largest_indexes,
        session_guards,
    );
    assert!(failed.is_empty(), "queries failed:\n{}", failed.join("\n"));

    // A query added to DbClient must be added above too.
    let defined = include_str!("../src/db.rs")
        .matches("define_query_method!(")
        .count();
    assert_eq!(
        ran.len(),
        defined,
        "every_query_runs_and_decodes doesn't run every query"
    );
}
