//! Staying up while the server comes and goes (#66, `specs/Reconnect.tla`):
//! neverlight-pgtop reconnects by itself, one attempt at a time, backing off while
//! the server's away, and checks every new connection's limits before
//! using it. The server is taken away by a proxy in front of it
//! (`flaky.rs`); the shared server itself stays up for the other tests.

use crate::common::*;
use crate::flaky::{Flaky, Mode};
use neverlight_pgtop_core::config::{LimitsVia, SessionLimits, SslMode};
use neverlight_pgtop_core::db::{DbClient, unreachable};
use neverlight_pgtop_core::link::Status;
use std::time::{Duration, Instant};

fn limits() -> SessionLimits {
    SessionLimits {
        connect_timeout_ms: 1_000,
        ..SessionLimits::default()
    }
}

/// neverlight-pgtop through `flaky`.
fn through(flaky: &Flaky, tls: SslMode, via: LimitsVia) -> DbClient {
    let mut remote = remote("127.0.0.1", mode(tls), limits());
    remote.port = flaky.port;
    remote.limits_via = via;
    client(&remote)
}

/// What a pane does each refresh: one query, unreachable or not.
async fn refresh(db: &DbClient) -> Result<(), bool> {
    db.database_sizes()
        .await
        .map(|_| ())
        .map_err(|e| unreachable(e.as_ref()))
}

/// Refresh like `panes` panes at once, every 100 ms, until one answers or
/// `within` passes: how long it took.
async fn until_answered(db: &DbClient, panes: usize, within: Duration) -> Option<Duration> {
    let start = Instant::now();
    while start.elapsed() < within {
        // Each pane's run is a task of its own, as in neverlight-pgtop.
        let runs: Vec<_> = (0..panes)
            .map(|_| {
                let db = db.clone();
                tokio::spawn(async move { refresh(&db).await })
            })
            .collect();
        let mut results = Vec::new();
        for run in runs {
            results.push(run.await.expect("run"));
        }
        for result in &results {
            assert!(
                matches!(result, Ok(()) | Err(true)),
                "only unreachable while the server's away: {results:?}"
            );
        }
        if results.iter().any(Result::is_ok) {
            return Some(start.elapsed());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    None
}

/// neverlight-pgtop's backends terminated from another session: the next refresh
/// gets a new connection, and any refresh in between is unreachable, not
/// an error to show.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn terminated_backends_are_replaced() {
    let role = unique("neverlight_pgtop_terminated");
    let setup = setup_session().await;
    setup
        .batch_execute(&format!(
            "CREATE ROLE {role} LOGIN PASSWORD '{}' IN ROLE pg_monitor",
            env("NEVERLIGHT_PGTOP_LIVE_PASSWORD")
        ))
        .await
        .expect("create role");
    let mut target = remote("localhost", mode(SslMode::Prefer), limits());
    target.user = role.clone();
    let db = client(&target);

    let first = refresh(&db).await;
    setup
        .batch_execute(&format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = '{role}'"
        ))
        .await
        .expect("terminate");
    let back = until_answered(&db, 4, Duration::from_secs(5)).await;
    let status = db.link_status();
    drop(db);
    setup
        .batch_execute(&format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = '{role}'; \
             DROP ROLE {role}"
        ))
        .await
        .expect("drop role");

    assert_eq!(first, Ok(()));
    assert!(back.is_some(), "no answer within 5 s of the terminate");
    assert_eq!(status, Status::Connected);
}

/// A backend terminated just as its connection is used: the query's reply
/// is the server's FATAL (57P01), on a socket the client hasn't seen close
/// yet. That's unreachable too, not an error to show. Repeated, because
/// which of the two the client sees first is a race.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_query_answered_by_the_termination_is_unreachable() {
    let role = unique("neverlight_pgtop_racing");
    let setup = setup_session().await;
    setup
        .batch_execute(&format!(
            "CREATE ROLE {role} LOGIN PASSWORD '{}' IN ROLE pg_monitor",
            env("NEVERLIGHT_PGTOP_LIVE_PASSWORD")
        ))
        .await
        .expect("create role");
    let mut target = remote("localhost", mode(SslMode::Prefer), limits());
    target.user = role.clone();
    let db = client(&target);

    let mut results = Vec::new();
    for _ in 0..30 {
        results.push(refresh(&db).await);
        setup
            .batch_execute(&format!(
                "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = '{role}'"
            ))
            .await
            .expect("terminate");
        results.push(refresh(&db).await);
    }
    drop(db);
    setup
        .batch_execute(&format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = '{role}'; \
             DROP ROLE {role}"
        ))
        .await
        .expect("drop role");

    let errors: Vec<_> = results.iter().filter(|r| **r == Err(false)).collect();
    assert!(
        errors.is_empty(),
        "{} shown as errors: {results:?}",
        errors.len()
    );
}

/// The server goes away under four panes refreshing every 100 ms: neverlight-pgtop
/// sees it, tries one connect at a time, spaced by the backoff, and is
/// back within a backoff of the server's return.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_server_that_goes_away_is_retried_one_at_a_time_and_recovered() {
    let flaky = Flaky::start(env("NEVERLIGHT_PGTOP_LIVE_PORT").parse().expect(NEEDS_DB)).await;
    let db = through(&flaky, SslMode::Prefer, LimitsVia::Auto);
    assert_eq!(refresh(&db).await, Ok(()));

    flaky.cut(Mode::Down);
    let before = flaky.accepted();
    let away = Duration::from_secs(5);
    assert_eq!(
        until_answered(&db, 4, away).await,
        None,
        "answered while away"
    );
    let attempts = flaky.accepted() - before;
    let down = db.link_status();

    flaky.set(Mode::Up);
    let back = until_answered(&db, 4, Duration::from_secs(20)).await;

    // 5 s of 4 panes every 100 ms is 200 refreshes. Backing off 0.5-1,
    // 1-2, 2-4 s, 5 s holds at most 4 attempts, and the first.
    assert!(
        (1..=5).contains(&attempts),
        "{attempts} connects while away"
    );
    assert_eq!(flaky.most_open_while_down(), 1, "one attempt at a time");
    let Status::Reconnecting { attempt, .. } = down else {
        panic!("connected while away: {down:?}");
    };
    assert!(attempt >= 2, "the backoff grew: attempt {attempt}");
    // Back within the wait at that level (at most 4 s at level 3, 8 s at 4).
    assert!(
        back.is_some_and(|t| t <= Duration::from_secs(9)),
        "back after {back:?}"
    );
    assert_eq!(db.link_status(), Status::Connected);
}

/// The server comes back without neverlight-pgtop's limits (a pooler dropping the
/// startup options): the new connection is checked, refused and closed,
/// and the link says why. Once the limits hold again, neverlight-pgtop's back.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_server_back_without_the_limits_is_refused_and_says_so() {
    let flaky = Flaky::start(env("NEVERLIGHT_PGTOP_LIVE_PORT").parse().expect(NEEDS_DB)).await;
    let db = through(&flaky, SslMode::Disable, LimitsVia::Startup);
    assert_eq!(refresh(&db).await, Ok(()));

    flaky.cut(Mode::StripOptions);
    let refused = refresh(&db).await;
    let refused_again = refresh(&db).await;
    let status = db.link_status();

    flaky.set(Mode::Up);
    let back = until_answered(&db, 1, Duration::from_secs(10)).await;

    assert_eq!(refused, Err(true), "a query ran without the limits");
    assert_eq!(refused_again, Err(true));
    let Status::Reconnecting { cause, .. } = status else {
        panic!("connected without the limits: {status:?}");
    };
    assert!(
        cause.contains("didn't apply neverlight-pgtop's session limits"),
        "{cause}"
    );
    assert!(back.is_some(), "not back once the limits held");
}

/// A server that takes the connection and never answers: the pool's
/// create timeout gives up, and that counts as a failure, so neverlight-pgtop backs
/// off from a hanging server too.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_server_that_hangs_is_backed_off_from() {
    let flaky = Flaky::start(env("NEVERLIGHT_PGTOP_LIVE_PORT").parse().expect(NEEDS_DB)).await;
    flaky.set(Mode::Hang);
    let db = through(&flaky, SslMode::Prefer, LimitsVia::Auto);
    assert_eq!(refresh(&db).await, Err(true));
    let status = db.link_status();
    flaky.cut(Mode::Up);
    assert!(
        matches!(status, Status::Reconnecting { .. }),
        "a hung connect left the link {status:?}"
    );
}
