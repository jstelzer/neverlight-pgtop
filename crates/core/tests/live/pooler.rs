//! Through pgbouncer, which like RDS Proxy refuses startup options (#64):
//! limits_via picks SET there and the startup packet elsewhere, and either
//! way every session neverlight-pgtop gets holds its limits.

use crate::common::*;
use neverlight_pgtop_core::config::{LimitsVia, RemoteConfig, SessionLimits, SslMode};
use neverlight_pgtop_core::credentials::Password;
use neverlight_pgtop_core::db::DbClient;

/// A remote through pgbouncer (no TLS there: prefer falls back).
fn bouncer(via: LimitsVia) -> RemoteConfig {
    RemoteConfig {
        port: env("NEVERLIGHT_PGTOP_LIVE_BOUNCER_PORT")
            .parse()
            .expect(NEEDS_DB),
        limits_via: via,
        ..direct(via)
    }
}

fn direct(via: LimitsVia) -> RemoteConfig {
    RemoteConfig {
        limits_via: via,
        ..remote("localhost", mode(SslMode::Prefer), SessionLimits::default())
    }
}

/// A password the server will reject: the real one, altered at run time.
fn wrong_password() -> String {
    format!("{}-wrong", env("NEVERLIGHT_PGTOP_LIVE_PASSWORD"))
}

/// Every connection the pool can hold, at once, reports each limit.
async fn every_session_is_limited(db: &DbClient) {
    let limits = SessionLimits::default();
    let mut sessions = Vec::new();
    for _ in 0..limits.pool_size {
        sessions.push(db.session().await.expect("session"));
    }
    for session in &sessions {
        let row = session
            .query_one(
                "SELECT current_setting('default_transaction_read_only'), \
                        current_setting('statement_timeout'), current_setting('lock_timeout'), \
                        current_setting('idle_in_transaction_session_timeout')",
                &[],
            )
            .await
            .expect("settings");
        let got: (String, String, String, String) =
            (row.get(0), row.get(1), row.get(2), row.get(3));
        assert_eq!(
            got,
            ("on".into(), "10s".into(), "1s".into(), "10s".into()),
            "a pooled session without its limits"
        );
    }
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn auto_falls_back_to_set_through_a_pooler_that_refuses_options() {
    let remote = bouncer(LimitsVia::Auto);
    let db = client(&remote);
    assert_eq!(
        db.limits_applied_via(),
        None,
        "unresolved until it connects"
    );
    db.verify_session(&remote.limits)
        .await
        .expect("limits in force");
    assert_eq!(db.limits_applied_via(), Some(LimitsVia::Set));
    every_session_is_limited(&db).await;
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn startup_through_the_pooler_fails_with_its_refusal() {
    let remote = bouncer(LimitsVia::Startup);
    let Err(e) = client(&remote).verify_session(&remote.limits).await else {
        panic!("connected through pgbouncer with startup options");
    };
    let text = format!("{e:?}");
    assert!(text.contains("unsupported startup parameter"), "{text}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn auto_keeps_the_startup_packet_on_a_server_that_takes_it() {
    let remote = direct(LimitsVia::Auto);
    let db = client(&remote);
    db.verify_session(&remote.limits)
        .await
        .expect("limits in force");
    assert_eq!(db.limits_applied_via(), Some(LimitsVia::Startup));
    every_session_is_limited(&db).await;
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn set_works_on_a_server_that_takes_startup_options_too() {
    let remote = direct(LimitsVia::Set);
    let db = client(&remote);
    db.verify_session(&remote.limits)
        .await
        .expect("limits in force");
    every_session_is_limited(&db).await;
}

/// Only a refusal of the options switches to SET: a wrong password on a
/// server that takes them is reported as itself, and auto stays unresolved.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_wrong_password_is_not_taken_for_a_refusal() {
    let remote = direct(LimitsVia::Auto);
    let db = DbClient::new(&remote, Password::Fixed(wrong_password())).expect("pool");
    let Err(e) = db.verify_session(&remote.limits).await else {
        panic!("connected with the wrong password");
    };
    let text = format!("{e:?}");
    assert!(text.contains("password authentication failed"), "{text}");
    assert_eq!(db.limits_applied_via(), None);
}

/// pgbouncer refuses the options before it authenticates, so auto settles
/// on SET even with a wrong password; the password is still what's
/// reported.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_wrong_password_through_the_pooler_is_reported_as_itself() {
    let remote = bouncer(LimitsVia::Auto);
    let db = DbClient::new(&remote, Password::Fixed(wrong_password())).expect("pool");
    let Err(e) = db.verify_session(&remote.limits).await else {
        panic!("connected with the wrong password");
    };
    let text = format!("{e:?}");
    assert!(text.contains("authentication failed"), "{text}");
    assert!(!text.contains("unsupported startup parameter"), "{text}");
    assert_eq!(db.limits_applied_via(), Some(LimitsVia::Set));
}

/// A connection whose SET fails is never handed out: the SET's own error
/// is what comes back (verify_session would refuse it anyway, but the
/// cause would be lost).
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_connection_whose_set_fails_is_not_handed_out() {
    let mut remote = direct(LimitsVia::Set);
    // Over Postgres's 2^31 - 1 ms limit: the SET is rejected.
    remote.limits.statement_timeout_ms = u32::MAX;
    let Err(e) = client(&remote).verify_session(&remote.limits).await else {
        panic!("connected with a statement_timeout the server rejects");
    };
    let text = format!("{e:?}");
    assert!(text.contains("invalid value for parameter"), "{text}");
}
