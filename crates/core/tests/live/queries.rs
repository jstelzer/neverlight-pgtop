use crate::common::*;
use neverlight_pgtop_core::config::{SessionLimits, SslMode};
use neverlight_pgtop_core::db::DbClient;
use neverlight_pgtop_core::hunt::{Host, Status, Thresholds};
use std::time::Duration;

/// Give the server what neverlight-pgtop exists to show: a session idle in a
/// transaction holding a lock, another blocked on it, and a slow query.
/// SHARE blocks the waiter's EXCLUSIVE but not reads, so neverlight-pgtop's size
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
        .batch_execute(
            "BEGIN READ WRITE; CREATE TABLE IF NOT EXISTS neverlight_pgtop_busy (id int); COMMIT",
        )
        .await
        .expect("create neverlight_pgtop_busy");
    setup
        .batch_execute("BEGIN READ WRITE; LOCK TABLE neverlight_pgtop_busy IN SHARE MODE")
        .await
        .expect("hold the lock");
    let mut tasks = vec![tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(3)).await;
        drop(setup);
    })];
    for load in [
        "BEGIN READ WRITE; LOCK TABLE neverlight_pgtop_busy IN EXCLUSIVE MODE; COMMIT",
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

/// Run every query neverlight-pgtop has on `db`: the names run, and those that failed
/// with their error.
async fn run_every_query(db: &DbClient) -> (Vec<&'static str>, Vec<String>) {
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
        checkpoint_stats,
        io_stats,
        toast_stats,
        top_bar_info,
        top_bar_sample,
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
        invalid_indexes,
        unused_indexes,
        sequences_near_limit,
        vacuum_overdue,
        settings_not_in_effect,
        config_file_access,
        settings_pending_restart,
        file_settings_problems,
        hba_file_problems,
        ident_file_problems,
    );
    // The hunt's queries run through its checks: a check whose query fails
    // reports Error. A task of its own: polled inside this function's
    // (large, in a debug build) frame, it overflows a test thread's stack.
    ran.push("hunt");
    let hunter = db.clone();
    let hunt = tokio::spawn(async move {
        hunter
            // A memory, so the check that needs one runs its query too.
            .hunt(
                &Thresholds::default(),
                &Host {
                    memory_bytes: Some(1 << 40),
                },
            )
            .await
            .map_err(|e| format!("{e:?}"))
    });
    match hunt.await.expect("the hunt's task") {
        Ok(report) => failed.extend(
            report
                .checks
                .iter()
                .filter(|c| c.status == Status::Error)
                .map(|c| format!("hunt {}: {}", c.id, c.notes.join("; "))),
        ),
        Err(e) => failed.push(format!("hunt: {e:?}")),
    }
    (ran, failed)
}

/// Every query neverlight-pgtop runs, through its generated row type, on a busy server.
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
    let (ran, failed) = run_every_query(&db).await;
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

    // And every hunt query is one a check runs.
    let checks = include_str!("../../src/hunt/run.rs");
    let unused: Vec<_> = include_str!("../../../../queries/hunt.sql")
        .lines()
        .filter_map(|line| line.strip_prefix("--! "))
        .map(str::trim)
        .filter(|name| !checks.contains(&format!("{name}()")))
        .collect();
    assert!(unused.is_empty(), "no hunt check runs: {unused:?}");
}

/// The role the README recommends: `pg_monitor`, no superuser. Every query
/// runs without a permission error (a query that would fail without a
/// privilege checks for it first), and what it can't read says so.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn every_query_runs_as_pg_monitor() {
    let role = unique("neverlight_pgtop_monitor");
    let setup = setup_session().await;
    setup
        .batch_execute(&format!(
            "CREATE ROLE {role} LOGIN PASSWORD '{}' IN ROLE pg_monitor",
            env("NEVERLIGHT_PGTOP_LIVE_PASSWORD")
        ))
        .await
        .expect("create role");
    let mut monitor = remote("localhost", mode(SslMode::Prefer), SessionLimits::default());
    monitor.user = role.clone();
    let db = client(&monitor);

    let (_, failed) = run_every_query(&db).await;
    let settings = db.settings_not_in_effect().await;
    drop(db);
    setup
        .batch_execute(&format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = '{role}'; \
             DROP ROLE {role}"
        ))
        .await
        .expect("drop role");
    // These read the config files, which pg_monitor may not: neverlight-pgtop runs
    // them only after config_file_access says it can. Anything else failing
    // is a query pg_monitor should be able to run and can't.
    let needs_file_access = [
        "file_settings_problems",
        "hba_file_problems",
        "ident_file_problems",
    ];
    let unexpected: Vec<&String> = failed
        .iter()
        .filter(|f| {
            !needs_file_access
                .iter()
                .any(|q| f.starts_with(&format!("{q}: ")) && f.contains("E42501"))
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "queries failed as pg_monitor:\n{unexpected:#?}"
    );
    let Ok(settings) = settings else {
        panic!("settings_not_in_effect: {settings:?}");
    };
    let unchecked: Vec<&str> = settings
        .iter()
        .filter(|r| r.kind == "not checked")
        .map(|r| r.name.as_str())
        .collect();
    assert!(
        unchecked.contains(&"pg_show_all_file_settings()"),
        "pg_monitor can't read the config files and should be told: {settings:#?}"
    );
}
