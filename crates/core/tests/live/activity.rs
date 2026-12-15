//! The Activity and Main panes from before the health queries (#32), each
//! against the condition it shows: a session in the state the pane lists,
//! made with a plain session, found by its pid or name.

use crate::common::*;
use neverlight_pgtop_core::config::{SessionLimits, SslMode};
use std::time::Duration;
use tokio_postgres::Client;

/// Each statement on its own: a multi-statement batch is one implicit
/// transaction, which ALTER SYSTEM refuses and which keeps a CREATE from
/// other sessions until the whole batch commits.
async fn run_each(session: &Client, statements: &[String]) {
    for statement in statements {
        session.batch_execute(statement).await.expect(statement);
    }
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn active_connections_lists_a_session_by_its_name() {
    let name = unique("neverlight-pgtop-visible");
    let _session = session_named(&name).await;
    let rows = neverlight_pgtop()
        .active_connections()
        .await
        .expect("active_connections");
    let Some(row) = rows.iter().find(|r| r.application_name == name) else {
        panic!("{name} not listed: {rows:#?}");
    };
    assert_eq!(
        (row.datname.as_str(), row.usename.as_str()),
        ("postgres", "postgres")
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn idle_in_transaction_lists_an_open_transaction_and_not_an_idle_session() {
    let open = setup_session().await;
    open.batch_execute("BEGIN; SELECT 1").await.expect("begin");
    let idle = setup_session().await;
    let (open_pid, idle_pid) = (pid(&open).await, pid(&idle).await);
    let rows = neverlight_pgtop()
        .idle_in_transaction()
        .await
        .expect("idle_in_transaction");
    // Undone before any assertion, so a failure here leaves no open
    // transaction for the tests after it.
    open.batch_execute("ROLLBACK").await.expect("rollback");
    let Some(row) = rows.iter().find(|r| r.pid == open_pid) else {
        panic!("{open_pid} not listed: {rows:#?}");
    };
    assert_eq!(row.state, "idle in transaction");
    assert!(!row.xact_start.is_empty());
    assert!(
        rows.iter().all(|r| r.pid != idle_pid),
        "an idle session: {rows:#?}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn long_running_transactions_lists_a_snapshot_holder() {
    let holder = setup_session().await;
    holder
        .batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ; SELECT 1")
        .await
        .expect("snapshot");
    let holder_pid = pid(&holder).await;
    let rows = neverlight_pgtop()
        .long_running_transactions()
        .await
        .expect("long_running_transactions");
    holder.batch_execute("COMMIT").await.expect("commit");
    let Some(row) = rows.iter().find(|r| r.pid == holder_pid) else {
        panic!("{holder_pid} not listed: {rows:#?}");
    };
    assert!(
        !row.backend_xmin.is_empty() && !row.xact_start.is_empty(),
        "{row:?}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn slow_queries_lists_a_running_statement_with_its_duration() {
    let (sleeper, task) = blocked("SELECT pg_sleep(3)".to_string()).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    let rows = neverlight_pgtop()
        .slow_queries()
        .await
        .expect("slow_queries");
    task.await.expect("sleep");
    let Some(row) = rows.iter().find(|r| r.pid == sleeper) else {
        panic!("{sleeper} not listed: {rows:#?}");
    };
    assert_eq!(row.state, "active");
    assert!(row.query.contains("pg_sleep"), "{row:?}");
    assert!(row.duration.starts_with("00:00:0"), "{row:?}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn lock_info_lists_a_waiter_first_and_the_holders_lock() {
    let table = unique("neverlight_pgtop_locked");
    let holder = setup_session().await;
    run_each(
        &holder,
        &[
            format!("CREATE TABLE {table} (id int)"),
            format!("BEGIN; LOCK TABLE {table} IN ACCESS EXCLUSIVE MODE"),
        ],
    )
    .await;
    let holder_pid = pid(&holder).await;
    let (waiter, task) = blocked(format!("SELECT * FROM {table}")).await;
    settle().await;
    let rows = neverlight_pgtop().lock_info().await.expect("lock_info");
    holder.batch_execute("COMMIT").await.expect("release");
    task.await.expect("waiter");
    holder
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .expect("drop");
    let Some(first) = rows.first() else {
        panic!("no locks");
    };
    assert!(
        !first.granted && first.pid == waiter,
        "the waiter first: {rows:#?}"
    );
    assert!(
        rows.iter().any(|r| r.pid == holder_pid
            && r.granted
            && r.locktype == "relation"
            && r.mode == "AccessExclusiveLock"),
        "{rows:#?}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn high_io_tables_ranks_a_scanned_table_with_its_scans() {
    let setup = setup_session().await;
    let table = unique("neverlight_pgtop_scanned");
    setup
        .batch_execute(&format!("CREATE TABLE {table} (id int)"))
        .await
        .expect("create");
    for _ in 0..200 {
        setup
            .batch_execute(&format!("SELECT count(*) FROM {table}"))
            .await
            .expect("scan");
    }
    setup
        .batch_execute("SELECT pg_stat_force_next_flush()")
        .await
        .expect("flush");
    setup.batch_execute("SELECT 1").await.expect("flush");
    let db = neverlight_pgtop();
    let row = eventually("the scans in high_io_tables", || async {
        let rows = db.high_io_tables().await.expect("high_io_tables");
        rows.into_iter()
            .find(|r| r.table == table && r.seq_scan >= 200)
    })
    .await;
    assert_eq!(row.idx_scan, 0);
    setup
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .expect("drop");
}

/// Autovacuum running is a moment, not a state, so this makes one last: a
/// 1 s naptime server-wide and a table whose vacuum is throttled to a crawl
/// (the throwaway server is this test's alone; one test at a time).
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn auto_vacuum_stats_shows_an_autovacuum_in_progress() {
    let setup = setup_session().await;
    let table = unique("neverlight_pgtop_autovac");
    run_each(
        &setup,
        &[
            format!(
                "CREATE TABLE {table} (id int) WITH (autovacuum_vacuum_cost_delay = 100, \
                     autovacuum_vacuum_cost_limit = 1, autovacuum_vacuum_threshold = 0, \
                     autovacuum_vacuum_scale_factor = 0)"
            ),
            format!("INSERT INTO {table} SELECT generate_series(1, 200000)"),
            format!("DELETE FROM {table}"),
            "SELECT pg_stat_force_next_flush()".to_string(),
            "ALTER SYSTEM SET autovacuum_naptime = 1".to_string(),
            "SELECT pg_reload_conf()".to_string(),
        ],
    )
    .await;
    let db = neverlight_pgtop();
    let seen = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let rows = db.auto_vacuum_stats().await.expect("auto_vacuum_stats");
            if let Some(row) = rows.into_iter().find(|r| r.table_name == table) {
                return row;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    })
    .await;
    run_each(
        &setup,
        &[
            "ALTER SYSTEM RESET autovacuum_naptime".to_string(),
            "SELECT pg_reload_conf()".to_string(),
            format!("DROP TABLE {table}"),
        ],
    )
    .await;
    let row = seen.expect("an autovacuum of the table within 60 s");
    assert_eq!(
        (row.database_name.as_str(), row.schema_name.as_str()),
        ("postgres", "public")
    );
    assert!(row.heap_blks_total > 0 && !row.phase.is_empty(), "{row:?}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn temp_file_usage_counts_a_sort_that_spilled() {
    let db = neverlight_pgtop();
    let before = db.temp_file_usage().await.expect("temp_file_usage");
    let Some(before) = before.into_iter().find(|r| r.datname == "postgres") else {
        panic!("no postgres row");
    };
    let setup = setup_session().await;
    run_each(
        &setup,
        &[
            "SET work_mem = '64kB'".to_string(),
            "SELECT i FROM generate_series(1, 200000) i ORDER BY random()".to_string(),
            "SELECT pg_stat_force_next_flush()".to_string(),
            "SELECT 1".to_string(),
        ],
    )
    .await;
    eventually("the spill in temp_file_usage", || async {
        let rows = db.temp_file_usage().await.expect("temp_file_usage");
        rows.into_iter().find(|r| {
            r.datname == "postgres"
                && r.temp_files > before.temp_files
                && r.temp_bytes > before.temp_bytes
        })
    })
    .await;
}

/// A role without `pg_read_all_stats` sees other sessions' queries as
/// `<insufficient privilege>`: the top bar sample says so (#67), and a grant
/// made while neverlight-pgtop runs shows at the next sample, on the same pool.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_role_without_pg_read_all_stats_is_reported_limited_until_granted() {
    use neverlight_pgtop_core::sessions::Sessions;
    let role = unique("neverlight_pgtop_reader");
    let setup = setup_session().await;
    setup
        .batch_execute(&format!(
            "CREATE ROLE {role} LOGIN PASSWORD '{}'",
            env("NEVERLIGHT_PGTOP_LIVE_PASSWORD")
        ))
        .await
        .expect("create role");
    let mut reader = remote("localhost", mode(SslMode::Prefer), SessionLimits::default());
    reader.user = role.clone();
    let db = client(&reader);

    let limited = db.top_bar_sample().await.map(|s| s.sessions);
    // The premise: setup's session, another role's, has its query hidden.
    let hidden = db.active_connections().await.map(|rows| {
        rows.iter()
            .any(|r| r.usename != role && r.query == "<insufficient privilege>")
    });
    setup
        .batch_execute(&format!("GRANT pg_monitor TO {role}"))
        .await
        .expect("grant");
    let granted = db.top_bar_sample().await.map(|s| s.sessions);
    drop(db);
    setup
        .batch_execute(&format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = '{role}'; \
             DROP ROLE {role}"
        ))
        .await
        .expect("drop role");

    assert!(
        matches!(hidden, Ok(true)),
        "other sessions' queries: {hidden:?}"
    );
    assert!(matches!(limited, Ok(Sessions::OwnOnly)), "{limited:?}");
    assert!(matches!(granted, Ok(Sessions::All)), "{granted:?}");
}
