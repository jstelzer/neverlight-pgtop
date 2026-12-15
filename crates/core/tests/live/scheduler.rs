//! The scheduler against a real server (#35): runs `pg_sleep` as its
//! queries and counts what neverlight-pgtop has running in pg_stat_activity.

use crate::common::*;
use neverlight_pgtop_core::cancel::{CancelSlot, SessionError, with_cancel_slot};
use neverlight_pgtop_core::config::SessionLimits;
use neverlight_pgtop_core::runner::{Exec, Runner, Update};
use neverlight_pgtop_core::scheduler::Pacing;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio_postgres::Client;

/// A query is a number of seconds to sleep on the server. Counts its runs.
fn sleeper(started: Arc<AtomicUsize>) -> Exec<u32, Result<(), String>> {
    Arc::new(move |secs, db| {
        started.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            let session = db.session().await.map_err(|e| e.to_string())?;
            session
                .batch_execute(&format!("SELECT pg_sleep({secs})"))
                .await
                .map_err(|e| e.to_string())
        })
    })
}

/// neverlight-pgtop's sessions running a sleep right now, by the server's count.
async fn sleeping(observer: &Client) -> i64 {
    observer
        .query_one(
            "SELECT count(*) FROM pg_stat_activity \
             WHERE application_name = 'neverlight-pgtop' AND state = 'active' \
               AND query LIKE 'SELECT pg_sleep%'",
            &[],
        )
        .await
        .expect("count sleepers")
        .get(0)
}

fn pacing(base: Duration, deadline: Duration) -> Pacing {
    Pacing {
        base,
        max: base * 20,
        deadline,
    }
}

const TICK: Duration = Duration::from_millis(100);

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn panes_sharing_a_slow_query_run_it_once_without_piling_up() {
    let observer = setup_session().await;
    let started = Arc::new(AtomicUsize::new(0));
    let mut runner = Runner::new(
        neverlight_pgtop(),
        &SessionLimits::default(),
        sleeper(started.clone()),
    );
    // Three panes on a 2 s query refreshed every 500 ms: the old TUI started
    // a run per pane per refresh, piling up behind the slow server.
    let every = pacing(Duration::from_millis(500), Duration::from_secs(15));
    for pane in 0..3u8 {
        runner.want(pane, Some((2, every)));
    }
    let mut most = 0;
    let mut answers = 0;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        for update in runner.tick() {
            if let Update::Answered { result, .. } = update {
                result.expect("the sleep");
                answers += 1;
            }
        }
        most = most.max(sleeping(&observer).await);
        assert!(runner.in_flight() <= 1, "over the budget of 1");
        tokio::time::sleep(TICK).await;
    }
    assert_eq!(most, 1, "the server never had more than one, and had it");
    assert_eq!(
        started.load(Ordering::SeqCst),
        1,
        "a 2 s run backs off to 8 s"
    );
    assert_eq!(answers, 1);
}

/// Tick until `done`, for up to `within`.
async fn tick_until(
    runner: &mut Runner<u8, u32, Result<(), String>>,
    within: Duration,
    mut done: impl FnMut(&[Update<u32, Result<(), String>>], usize) -> bool,
) -> bool {
    let until = Instant::now() + within;
    while Instant::now() < until {
        let updates = runner.tick();
        if done(&updates, runner.in_flight()) {
            return true;
        }
        tokio::time::sleep(TICK).await;
    }
    false
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn switching_away_cancels_the_run_on_the_server() {
    let observer = setup_session().await;
    let mut runner = Runner::new(
        neverlight_pgtop(),
        &SessionLimits::default(),
        sleeper(Arc::new(AtomicUsize::new(0))),
    );
    runner.want(
        0u8,
        Some((30, pacing(Duration::from_secs(5), Duration::from_secs(60)))),
    );
    let until = Instant::now() + Duration::from_secs(10);
    while sleeping(&observer).await != 1 {
        assert!(Instant::now() < until, "the run never reached the server");
        runner.tick();
        tokio::time::sleep(TICK).await;
    }

    let switched = Instant::now();
    runner.want(0, None);
    assert!(
        tick_until(
            &mut runner,
            Duration::from_secs(5),
            |_, in_flight| in_flight == 0
        )
        .await,
        "the slot wasn't freed: the server didn't confirm the cancel"
    );
    assert_eq!(sleeping(&observer).await, 0, "still running on the server");
    assert!(switched.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_run_past_its_deadline_times_out_and_is_cancelled() {
    let observer = setup_session().await;
    let mut runner = Runner::new(
        neverlight_pgtop(),
        &SessionLimits::default(),
        sleeper(Arc::new(AtomicUsize::new(0))),
    );
    runner.want(
        0u8,
        Some((30, pacing(Duration::from_secs(5), Duration::from_secs(1)))),
    );
    let mut timed_out = false;
    assert!(
        tick_until(&mut runner, Duration::from_secs(5), |updates, _| {
            timed_out |= updates
                .iter()
                .any(|u| matches!(u, Update::TimedOut { query: 30, .. }));
            timed_out
        })
        .await,
        "no timeout reported"
    );
    assert!(
        tick_until(
            &mut runner,
            Duration::from_secs(5),
            |_, in_flight| in_flight == 0
        )
        .await,
        "the timed-out run wasn't cancelled and confirmed"
    );
    assert_eq!(sleeping(&observer).await, 0, "still running on the server");
}

/// A cancel request names a connection, not a query: one that arrives after
/// its run finished lands on whatever that connection runs next. Here a run
/// finishes, its consumer switches (so the scheduler, not yet told, cancels
/// it) and the next run starts at once on the same pooled connection. It
/// must answer, not be cancelled by the first run's request.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_late_cancel_never_lands_on_the_next_run() {
    for attempt in 0..10 {
        let mut runner = Runner::new(
            neverlight_pgtop(),
            &SessionLimits::default(),
            sleeper(Arc::new(AtomicUsize::new(0))),
        );
        let every = pacing(Duration::from_secs(60), Duration::from_secs(30));
        runner.want(0u8, Some((0, every)));
        // pg_sleep(0) answers at once; leave its result uncollected.
        tokio::time::sleep(Duration::from_millis(300)).await;
        runner.want(0, Some((1, every)));
        let mut answer = None;
        assert!(
            tick_until(&mut runner, Duration::from_secs(10), |updates, _| {
                for update in updates {
                    if let Update::Answered {
                        query: 1, result, ..
                    } = update
                    {
                        answer = Some(result.clone());
                    }
                }
                answer.is_some()
            })
            .await,
            "attempt {attempt}: the next run never answered"
        );
        assert_eq!(
            answer,
            Some(Ok(())),
            "attempt {attempt}: the next run was cancelled"
        );
    }
}

async fn backend_pid(session: &neverlight_pgtop_core::cancel::Session) -> i32 {
    session
        .query_one("SELECT pg_backend_pid()", &[])
        .await
        .expect("pid")
        .get(0)
}

/// The narrow case of the race above: the cancel takes the token while the
/// query runs, and the query finishes before the request arrives. The
/// connection the request names must be closed, not handed to the next run.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_cancelled_runs_connection_is_never_reused() {
    let db = neverlight_pgtop();
    let slot = CancelSlot::default();
    let pid = with_cancel_slot(slot.clone(), async {
        let session = db.session().await.expect("session");
        let pid = backend_pid(&session).await;
        assert!(
            slot.cancel().is_some(),
            "a running session leaves its token"
        );
        pid
    })
    .await;
    for _ in 0..3 {
        let session = db.session().await.expect("session");
        assert_ne!(
            backend_pid(&session).await,
            pid,
            "the cancelled connection was reused"
        );
    }
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_run_cancelled_before_its_connection_never_queries() {
    let db = neverlight_pgtop();
    let slot = CancelSlot::default();
    assert!(
        slot.cancel().is_none(),
        "nothing on the server to cancel yet"
    );
    let session = with_cancel_slot(slot, db.session()).await;
    assert!(matches!(session, Err(SessionError::Cancelled)));
}
