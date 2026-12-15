//! Hunter's phase 4 rules (#80), advice, each through its lifecycle on the
//! test server: checkpoints forced, temp files spilled, work_mem weighed
//! against a host's memory. Statistics arrive asynchronously, so a finding
//! that depends on them is waited for.

use crate::common::*;
use crate::hunt::{found, hunt, hunt_on, no_errors, setup};
use neverlight_pgtop_core::hunt::{Host, Kind, Severity, Status};

/// The checkpointer's statistics reset, then twelve CHECKPOINTs: every
/// checkpoint requested, medium. Reset again: too few to judge, gone.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn checkpoints_forced_before_their_time_are_advice_until_reset() {
    setup("SELECT pg_stat_reset_shared('checkpointer')").await;
    for _ in 0..12 {
        setup("CHECKPOINT").await;
    }
    let db = neverlight_pgtop();
    let rule = "performance.checkpoint_pressure";
    let forced = eventually("the checkpoints in the statistics", || async {
        let report = hunt(&db).await;
        found(&report, rule, "checkpointer")
            .is_some()
            .then_some(report)
    })
    .await;
    setup("SELECT pg_stat_reset_shared('checkpointer')").await;
    let reset = eventually("the reset", || async {
        let report = hunt(&db).await;
        found(&report, rule, "checkpointer")
            .is_none()
            .then_some(report)
    })
    .await;

    no_errors(&forced);
    let finding = found(&forced, rule, "checkpointer").expect("found");
    assert_eq!(
        (finding.severity, finding.kind),
        (Severity::Medium, Kind::Advice),
        "{finding:#?}"
    );
    no_errors(&reset);
}

async fn spill(database: &str) {
    session_on(database)
        .await
        .batch_execute(
            "SET work_mem = '64kB'; \
             SELECT count(*) FROM (SELECT g FROM generate_series(1, 200000) g ORDER BY g DESC) s",
        )
        .await
        .expect("a sort that spills");
}

/// A database whose statistics were never reset has no window: its temp
/// files give no rate, and a small total isn't reported. Reset, the same
/// spill over seconds is a rate, medium. Reset again: gone.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn temp_file_churn_needs_a_window_and_is_advice_until_reset() {
    let database = unique("hunt_spill");
    setup(&format!("CREATE DATABASE {database}")).await;
    spill(&database).await;
    let db = neverlight_pgtop();
    let rule = "performance.temp_file_churn";
    let temp_bytes = || async {
        setup_session()
            .await
            .query_one(
                "SELECT temp_bytes, stats_reset IS NULL FROM pg_stat_database WHERE datname = $1",
                &[&database],
            )
            .await
            .map(|row| (row.get::<_, i64>(0), row.get::<_, bool>(1)))
            .expect("pg_stat_database")
    };
    let (spilled, never_reset) = eventually("the spill in the statistics", || async {
        let (bytes, never_reset) = temp_bytes().await;
        (bytes > 0).then_some((bytes, never_reset))
    })
    .await;
    let unknown = hunt(&db).await;

    session_on(&database)
        .await
        .batch_execute("SELECT pg_stat_reset()")
        .await
        .expect("reset");
    spill(&database).await;
    let rated = eventually("the spill after the reset", || async {
        let report = hunt(&db).await;
        found(&report, rule, &database).is_some().then_some(report)
    })
    .await;
    session_on(&database)
        .await
        .batch_execute("SELECT pg_stat_reset()")
        .await
        .expect("reset");
    let reset = eventually("the reset", || async {
        let report = hunt(&db).await;
        found(&report, rule, &database).is_none().then_some(report)
    })
    .await;
    setup(&format!("DROP DATABASE {database} WITH (FORCE)")).await;

    assert!(never_reset, "a new database's statistics were never reset");
    assert!(spilled > 0);
    no_errors(&unknown);
    assert!(
        found(&unknown, rule, &database).is_none(),
        "no window, no rate: {unknown:#?}"
    );
    let finding = found(&rated, rule, &database).expect("found");
    assert_eq!(
        (finding.severity, finding.kind),
        (Severity::Medium, Kind::Advice),
        "{finding:#?}"
    );
    assert!(
        finding.evidence.iter().any(|e| e.name == "per_day"),
        "{finding:#?}"
    );
    no_errors(&reset);
}

/// Without the host's memory the check says what it needs; with 64 MiB,
/// the test server's work_mem for all its connections is too much; with
/// 1 TiB, it isn't.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn work_mem_is_weighed_only_against_a_memory_the_remote_gives() {
    let db = neverlight_pgtop();
    let rule = "configuration.work_mem_overcommit";
    let unknown = hunt_on(&db, &Host::default()).await;
    let small = hunt_on(
        &db,
        &Host {
            memory_bytes: Some(64 << 20),
        },
    )
    .await;
    let large = hunt_on(
        &db,
        &Host {
            memory_bytes: Some(1 << 40),
        },
    )
    .await;

    let check = unknown
        .checks
        .iter()
        .find(|c| c.id == "work_mem")
        .expect("the check");
    assert_eq!(check.status, Status::NotChecked);
    assert!(check.notes.join(" ").contains("memory"), "{check:#?}");
    assert!(found(&unknown, rule, "work_mem").is_none());
    no_errors(&small);
    let finding = found(&small, rule, "work_mem").expect("found");
    assert_eq!(
        (finding.severity, finding.kind),
        (Severity::Medium, Kind::Advice),
        "{finding:#?}"
    );
    no_errors(&large);
    assert!(found(&large, rule, "work_mem").is_none());
}
