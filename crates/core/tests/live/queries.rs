use crate::common::*;
use pgtop_core::config::{SessionLimits, SslMode};
use pgtop_core::db::DbClient;
use std::time::Duration;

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
        wraparound_risk,
        replication_slots,
        xmin_horizon,
        prepared_xacts,
        wait_events,
        connection_headroom,
        pg_stat_statements_status,
        pg_stat_statements_top,
        top_statements,
        replication_lag,
        wal_archiver,
        database_counters,
        maintenance_progress,
    );
    assert!(failed.is_empty(), "queries failed:\n{}", failed.join("\n"));

    // A query added to DbClient must be added above too.
    let defined: Vec<&str> = include_str!("../../src/db.rs")
        .split("define_query_method!(")
        .skip(1)
        .filter_map(|rest| rest.split(',').next())
        .map(str::trim)
        .filter(|name| !name.is_empty() && !name.contains(char::is_whitespace))
        .collect();
    let missing: Vec<_> = defined.iter().filter(|d| !ran.contains(d)).collect();
    assert!(
        !defined.is_empty() && missing.is_empty(),
        "every_query_runs_and_decodes doesn't run: {missing:?}"
    );
}
