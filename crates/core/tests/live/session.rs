use crate::common::*;
use neverlight_pgtop_core::config::{RemoteConfig, SessionLimits, SslMode};
use std::time::{Duration, Instant};
use tokio_postgres::error::SqlState;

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
        version.starts_with(&env("NEVERLIGHT_PGTOP_LIVE_VERSION")),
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
    assert_eq!(guards.application_name, "neverlight-pgtop");
    assert_eq!(guards.read_only, "on");
    assert_eq!(guards.statement_timeout, "10s");
    assert_eq!(guards.lock_timeout, "1s");
    assert_eq!(guards.idle_in_transaction_timeout, "10s");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn session_refuses_writes() {
    // default_transaction_read_only: a write outside an explicit
    // BEGIN READ WRITE fails. neverlight-pgtop never opens one; a role without write
    // privileges is what makes it absolute (docs/architecture.md).
    let db = client(&remote(
        "localhost",
        mode(SslMode::Prefer),
        SessionLimits::default(),
    ));
    let conn = db.pool.get().await.expect("connect");
    let Err(e) = conn
        .batch_execute("CREATE TABLE neverlight_pgtop_must_not_exist (id int)")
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

/// The top bar's `ssl` (its plaintext marker) is its own session's
/// encryption, from every sample: plaintext under `disable`, TLS under
/// `require`.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn the_top_bar_reports_whether_its_session_is_encrypted() {
    let limits = SessionLimits::default();
    for (mode_, want) in [(SslMode::Disable, false), (SslMode::Require, true)] {
        let db = client(&remote("localhost", mode(mode_), limits));
        let info = db.top_bar_info().await.expect("top bar").remove(0);
        assert_eq!(info.ssl, want, "sslmode {mode_}");
    }
}
