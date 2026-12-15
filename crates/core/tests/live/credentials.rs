//! The pool asks the remote's password source on every new connection
//! (#65), and only then: a `command` source that counts its runs.

use crate::common::*;
use neverlight_pgtop_core::config::{RemoteConfig, SessionLimits, SslMode};
use neverlight_pgtop_core::credentials::Password;
use neverlight_pgtop_core::db::DbClient;
use std::path::Path;

fn local() -> RemoteConfig {
    remote("localhost", mode(SslMode::Prefer), SessionLimits::default())
}

/// A command that adds one to `count` in `dir`, then prints the password
/// (from the environment: it's never in the command line).
fn counting(dir: &Path) -> Password {
    Password::Command(format!(
        "cd '{}' && echo $(( $(cat count 2>/dev/null || echo 0) + 1 )) > count \
         && printf '%s\\n' \"$NEVERLIGHT_PGTOP_LIVE_PASSWORD\"",
        dir.display()
    ))
}

fn runs(dir: &Path) -> u32 {
    std::fs::read_to_string(dir.join("count"))
        .map(|n| n.trim().parse().expect("a count"))
        .unwrap_or(0)
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_command_runs_once_per_new_connection() {
    let dir = tempfile::tempdir().unwrap();
    let remote = local();
    let pool_size = remote.limits.pool_size as u32;
    let db = DbClient::new(&remote, counting(dir.path())).expect("pool");
    assert_eq!(runs(dir.path()), 0, "nothing runs before a connection");
    db.verify_session(&remote.limits)
        .await
        .expect("limits in force");
    assert_eq!(runs(dir.path()), 1);

    // Every connection the pool holds, at once: one run each.
    let mut held = Vec::new();
    for _ in 0..pool_size {
        held.push(db.session().await.expect("session"));
    }
    assert_eq!(
        runs(dir.path()),
        pool_size,
        "the first is reused, the rest new"
    );

    // Back to the pool and out again: reused, so no runs.
    let mut pids = Vec::new();
    for session in &held {
        let row = session
            .query_one("SELECT pg_backend_pid()", &[])
            .await
            .expect("pid");
        pids.push(row.get::<_, i32>(0));
    }
    held.clear();
    for _ in 0..pool_size {
        held.push(db.session().await.expect("session"));
    }
    assert_eq!(
        runs(dir.path()),
        pool_size,
        "pooled connections ask nothing"
    );

    // One closed by the server: its replacement asks again.
    held.clear();
    let admin = setup_session().await;
    admin
        .execute("SELECT pg_terminate_backend($1)", &[&pids[0]])
        .await
        .expect("terminate");
    eventually("the replacement connection's run", || async {
        let sessions: Vec<_> = {
            let mut s = Vec::new();
            for _ in 0..pool_size {
                s.push(db.session().await.ok()?);
            }
            s
        };
        drop(sessions);
        (runs(dir.path()) == pool_size + 1).then_some(())
    })
    .await;
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_failed_command_is_reported_with_its_stderr_only() {
    let remote = local();
    let failing = Password::Command(
        "echo not-for-display; echo 'no token: run login first' >&2; exit 2".into(),
    );
    let db = DbClient::new(&remote, failing).expect("pool");
    let Err(e) = db.verify_session(&remote.limits).await else {
        panic!("connected without a password");
    };
    let text = neverlight_pgtop_core::db::describe(e.as_ref());
    assert!(text.contains("no token: run login first"), "{text}");
    assert!(!text.contains("not-for-display"), "{text}");
}
