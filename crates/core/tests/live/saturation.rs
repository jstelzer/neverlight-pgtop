//! Each saturation query against the condition it exists to show. The test
//! server (`just test-live`) is set up for the ones a session can't create:
//! pg_stat_statements preloaded, an archive_command that always fails, and a
//! standby whose replay is held back.

use crate::common::*;
use neverlight_pgtop_core::config::{SessionLimits, SslMode};
use neverlight_pgtop_core::db::{DbClient, STATEMENTS_NOT_INSTALLED};
use tokio_postgres::Client;

/// neverlight-pgtop's client on another database of the test server.
fn neverlight_pgtop_on(database: &str) -> DbClient {
    let mut remote = remote("localhost", mode(SslMode::Prefer), SessionLimits::default());
    remote.database = database.to_owned();
    client(&remote)
}

async fn headroom(db: &DbClient) -> i64 {
    let rows = db.connection_headroom().await.expect("connection_headroom");
    let Some(free) = rows.iter().find(|r| r.kind == "headroom") else {
        panic!("no headroom row: {rows:#?}");
    };
    free.connections
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn connection_headroom_counts_a_herd_of_sessions() {
    const HERD: usize = 8;
    let app = unique("neverlight_pgtop_herd");
    let db = neverlight_pgtop();
    // Earlier tests' sessions are gone by now; neverlight-pgtop's one stays open.
    settle().await;
    let before = headroom(&db).await;
    let mut herd: Vec<Client> = Vec::new();
    for _ in 0..HERD {
        herd.push(session_named(&app).await);
    }

    let rows = db.connection_headroom().await.expect("connection_headroom");
    let after = headroom(&db).await;
    drop(herd);
    let Some(top) = rows.iter().find(|r| r.kind == "application") else {
        panic!("no application rows: {rows:#?}");
    };
    assert_eq!(
        (top.name.as_str(), top.connections),
        (app.as_str(), HERD as i64),
        "the herd isn't the top application: {rows:#?}"
    );
    assert_eq!(before - after, HERD as i64, "headroom {before} -> {after}");
    assert!(
        rows.iter().any(|r| r.kind == "limit" && r.connections > 0),
        "{rows:#?}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn top_statements_puts_a_slow_statement_first() {
    let setup = setup_session().await;
    // The alias survives pg_stat_statements' normalization; constants don't.
    let marker = unique("neverlight_pgtop_slow");
    setup
        .batch_execute("SELECT pg_stat_statements_reset()")
        .await
        .expect("reset");
    for _ in 0..3 {
        setup
            .batch_execute(&format!("SELECT pg_sleep(0.3) AS {marker}"))
            .await
            .expect("slow statement");
    }

    let rows = neverlight_pgtop()
        .top_statements()
        .await
        .expect("top_statements");
    let Some(first) = rows.first() else {
        panic!("no statements listed");
    };
    assert!(first.query.contains(&marker), "not first: {rows:#?}");
    assert_eq!(first.calls, 3, "{first:#?}");
    assert!(first.total_ms >= 900.0, "{first:#?}");
    assert!(first.top_by.contains("total"), "{first:#?}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn top_statements_says_when_the_extension_is_missing() {
    let setup = setup_session().await;
    let database = unique("neverlight_pgtop_nopss");
    setup
        .batch_execute(&format!("CREATE DATABASE {database}"))
        .await
        .expect("create database");

    let result = neverlight_pgtop_on(&database).top_statements().await;
    setup
        .batch_execute(&format!("DROP DATABASE {database} WITH (FORCE)"))
        .await
        .expect("drop database");
    let rows = match result {
        Ok(rows) => rows,
        Err(e) => panic!("an error instead of the notice: {e}"),
    };
    let queries: Vec<&str> = rows.iter().map(|r| r.query.as_str()).collect();
    assert_eq!(queries, [STATEMENTS_NOT_INSTALLED]);
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn replication_lag_shows_a_standby_behind_on_replay() {
    let standby = env("NEVERLIGHT_PGTOP_LIVE_STANDBY");
    let setup = setup_session().await;
    let table = unique("neverlight_pgtop_lag");
    // A commit the standby receives but, held back an hour, won't replay.
    setup
        .batch_execute(&format!(
            "CREATE TABLE {table} AS SELECT g FROM generate_series(1, 1000) g; DROP TABLE {table}"
        ))
        .await
        .expect("write WAL");

    let db = neverlight_pgtop();
    let row = eventually("the standby behind on replay", || async {
        let rows = db.replication_lag().await.expect("replication_lag");
        rows.into_iter()
            .find(|r| r.standby == standby && r.state == "streaming" && r.unreplayed_bytes > 0)
    })
    .await;
    assert_eq!(row.sync_state, "async", "{row:#?}");
    assert_eq!(row.client, "127.0.0.1", "{row:#?}");
    assert!(row.unreplayed_bytes >= row.unflushed_bytes, "{row:#?}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn wal_archiver_reports_a_failing_archive_command() {
    let db = neverlight_pgtop();
    let before = db.wal_archiver().await.expect("wal_archiver");
    let Some(before) = before.first().map(|r| r.failed_count) else {
        panic!("pg_stat_archiver has no row");
    };
    let setup = setup_session().await;
    let table = unique("neverlight_pgtop_archive");
    setup
        .batch_execute(&format!(
            "CREATE TABLE {table} (id int); DROP TABLE {table}; SELECT pg_switch_wal()"
        ))
        .await
        .expect("finish a segment");

    let row = eventually("a new archive failure", || async {
        let rows = db.wal_archiver().await.expect("wal_archiver");
        rows.into_iter().find(|r| r.failed_count > before)
    })
    .await;
    assert_eq!(row.archive_mode, "on", "{row:#?}");
    assert!(row.failing, "{row:#?}");
    assert!(!row.last_failed_wal.is_empty(), "{row:#?}");
    assert!(row.ready_to_archive > 0, "{row:#?}");
}

async fn deadlocks(db: &DbClient) -> i64 {
    let rows = db.database_counters().await.expect("database_counters");
    let Some(row) = rows.iter().find(|r| r.database == "postgres") else {
        panic!("postgres not listed: {rows:#?}");
    };
    row.deadlocks
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn database_counters_count_a_deadlock() {
    let db = neverlight_pgtop();
    let before = deadlocks(&db).await;
    let table = unique("neverlight_pgtop_deadlock");
    let one = setup_session().await;
    let two = setup_session().await;
    one.batch_execute(&format!(
        "CREATE TABLE {table} AS SELECT g AS id FROM generate_series(1, 2) g"
    ))
    .await
    .expect("create");
    one.batch_execute(&format!("BEGIN; UPDATE {table} SET id = id WHERE id = 1"))
        .await
        .expect("one takes row 1");
    two.batch_execute(&format!("BEGIN; UPDATE {table} SET id = id WHERE id = 2"))
        .await
        .expect("two takes row 2");
    // Each now wants the other's row; the deadlock detector ends one.
    let one_wants_two = format!("UPDATE {table} SET id = id WHERE id = 2");
    let two_wants_one = format!("UPDATE {table} SET id = id WHERE id = 1");
    let (a, b) = tokio::join!(
        one.batch_execute(&one_wants_two),
        two.batch_execute(&two_wants_one)
    );
    let deadlocked = [&a, &b]
        .iter()
        .filter(|r| matches!(r, Err(e) if sql_state(e) == Some(&tokio_postgres::error::SqlState::T_R_DEADLOCK_DETECTED)))
        .count();
    one.batch_execute("ROLLBACK").await.expect("one rolls back");
    two.batch_execute("ROLLBACK").await.expect("two rolls back");
    one.batch_execute(&format!("DROP TABLE {table}")).await.ok();
    assert_eq!(deadlocked, 1, "{a:?} {b:?}");

    eventually("the deadlock counted", || async {
        (deadlocks(&db).await > before).then_some(())
    })
    .await;
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn maintenance_progress_shows_an_index_build_waiting_for_writers() {
    let writer = setup_session().await;
    let table = unique("neverlight_pgtop_progress");
    writer
        .batch_execute(&format!("CREATE TABLE {table} (id int)"))
        .await
        .expect("create");
    // An open write: CREATE INDEX CONCURRENTLY waits for it to finish.
    writer
        .batch_execute(&format!("BEGIN; INSERT INTO {table} VALUES (1)"))
        .await
        .expect("open a write");
    let (build_pid, build) = blocked(format!("CREATE INDEX CONCURRENTLY ON {table} (id)")).await;

    let db = neverlight_pgtop();
    let row = eventually("the index build", || async {
        let rows = db
            .maintenance_progress()
            .await
            .expect("maintenance_progress");
        rows.into_iter().find(|r| r.pid == build_pid)
    })
    .await;
    writer
        .batch_execute("COMMIT")
        .await
        .expect("finish the write");
    build.await.expect("index build");
    writer
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .ok();
    assert_eq!(
        (row.command.as_str(), row.target.as_str()),
        ("CREATE INDEX CONCURRENTLY", table.as_str()),
        "{row:#?}"
    );
    assert!(row.phase.starts_with("waiting for"), "{row:#?}");
}

/// The top bar's rates (#31) are differences between two top bar
/// samples: its counters must move with the work the server does. A write
/// on another session shows as more transactions and more WAL.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn top_bar_counters_move_with_writes() {
    let db = neverlight_pgtop();
    let before = db.top_bar_sample().await.expect("top bar");
    assert!(!before.aurora, "stock Postgres");
    let wal = |sample: &neverlight_pgtop_core::top_bar::TopBarSample| {
        sample.wal_bytes.expect("a WAL counter")
    };
    let writer = setup_session().await;
    let table = unique("neverlight_pgtop_rates");
    writer
        .batch_execute(&format!(
            "CREATE TABLE {table} (n int); \
             INSERT INTO {table} SELECT generate_series(1, 20000); \
             SELECT pg_stat_force_next_flush();"
        ))
        .await
        .expect("write");
    writer.batch_execute("SELECT 1").await.expect("flush");
    let after = eventually("the write in the top bar's counters", || async {
        let now = db.top_bar_sample().await.expect("top bar");
        let moved = now.info.total_transactions > before.info.total_transactions
            && wal(&now) > wal(&before);
        moved.then_some(now)
    })
    .await;
    assert!(
        after.info.current_epoch > before.info.current_epoch,
        "the server clock moved"
    );
    let written = wal(&after) - wal(&before);
    assert!(written > 100_000, "20000 rows wrote {written} bytes of WAL");
    writer
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .expect("drop");
}

/// Aurora (`aurora_version()` resolves) refuses `pg_stat_get_wal()`: the
/// top bar sample doesn't ask it, and has no WAL counter, the rest intact.
/// Faked here with a function of that name.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn on_aurora_the_top_bar_skips_wal() {
    let admin = setup_session().await;
    admin
        .batch_execute(
            "CREATE FUNCTION public.aurora_version() RETURNS text LANGUAGE sql AS $$SELECT '17.11'$$",
        )
        .await
        .expect("fake aurora_version()");
    let sample = neverlight_pgtop().top_bar_sample().await;
    admin
        .batch_execute("DROP FUNCTION public.aurora_version()")
        .await
        .expect("drop it");
    let sample = sample.expect("top bar on Aurora");
    assert!(sample.aurora);
    assert_eq!(sample.wal_bytes, None);
    assert!(sample.info.total_transactions > 0);
}
