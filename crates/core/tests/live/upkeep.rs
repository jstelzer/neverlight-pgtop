//! Each schema and configuration query against the condition it exists to
//! show, and the Stats tab's checkpoint and I/O panes against activity
//! they must count.
//!
//! A session reports its statistics when it goes idle, at most once a
//! second and otherwise up to 10 s later: setup that a test reads back
//! through statistics ends with pg_stat_force_next_flush().

use crate::common::*;
use neverlight_pgtop_core::config::{SessionLimits, SslMode};
use tokio_postgres::error::SqlState;

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn invalid_indexes_lists_a_failed_concurrent_build() {
    let setup = setup_session().await;
    let table = unique("neverlight_pgtop_invalid");
    setup
        .batch_execute(&format!(
            "CREATE TABLE {table} (x int); INSERT INTO {table} VALUES (1), (1)"
        ))
        .await
        .expect("create");
    let failed = setup
        .batch_execute(&format!(
            "CREATE UNIQUE INDEX CONCURRENTLY {table}_x ON {table} (x)"
        ))
        .await;
    let Err(e) = failed else {
        panic!("a unique index over duplicates was built");
    };
    assert_eq!(sql_state(&e), Some(&SqlState::UNIQUE_VIOLATION), "{e}");

    let rows = neverlight_pgtop()
        .invalid_indexes()
        .await
        .expect("invalid_indexes");
    setup
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .expect("drop");
    let index = format!("public.{table}_x");
    let Some(row) = rows.iter().find(|r| r.index == index) else {
        panic!("{index} not listed: {rows:#?}");
    };
    assert_eq!(row.on_table, format!("public.{table}"), "{row:#?}");
    assert!(row.building.is_empty(), "{row:#?}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn unused_indexes_lists_only_the_unscanned_one() {
    let setup = setup_session().await;
    let table = unique("neverlight_pgtop_unused");
    setup
        .batch_execute(&format!(
            "CREATE TABLE {table} (id int PRIMARY KEY, a int, b int); \
             INSERT INTO {table} SELECT g, g, g FROM generate_series(1, 1000) g; \
             CREATE INDEX {table}_a ON {table} (a); \
             CREATE INDEX {table}_b ON {table} (b); \
             ANALYZE {table}"
        ))
        .await
        .expect("create");
    setup
        .batch_execute(&format!(
            "SET enable_seqscan = off; SELECT * FROM {table} WHERE a = 5; \
             SELECT pg_stat_force_next_flush()"
        ))
        .await
        .expect("scan index a");

    let (used, unused, pkey) = (
        format!("public.{table}_a"),
        format!("public.{table}_b"),
        format!("public.{table}_pkey"),
    );
    let db = neverlight_pgtop();
    let rows = eventually("index a's scan counted", || async {
        let rows = db.unused_indexes().await.expect("unused_indexes");
        (!rows.iter().any(|r| r.index == used)).then_some(rows)
    })
    .await;
    setup
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .expect("drop");
    assert!(
        rows.iter().any(|r| r.index == unused),
        "{unused} not listed: {rows:#?}"
    );
    assert!(
        !rows.iter().any(|r| r.index == pkey),
        "the primary key backs a constraint: {rows:#?}"
    );
}

/// 95% of int4's range.
const NEAR_INT4_MAX: i64 = 2_040_109_465;

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn sequences_near_limit_flags_the_sequence_and_the_int4_column() {
    let setup = setup_session().await;
    let serial = unique("neverlight_pgtop_serial");
    let narrow = unique("neverlight_pgtop_narrow");
    // A serial at 95%; and a bigint sequence, nowhere near its own limit,
    // feeding an int4 column at 95% of the column's.
    setup
        .batch_execute(&format!(
            "CREATE TABLE {serial} (id serial); \
             SELECT setval('{serial}_id_seq', {NEAR_INT4_MAX}); \
             CREATE TABLE {narrow} (id int); \
             CREATE SEQUENCE {narrow}_seq OWNED BY {narrow}.id; \
             SELECT setval('{narrow}_seq', {NEAR_INT4_MAX})"
        ))
        .await
        .expect("create");

    let rows = neverlight_pgtop()
        .sequences_near_limit()
        .await
        .expect("sequences_near_limit");
    setup
        .batch_execute(&format!("DROP TABLE {serial}; DROP TABLE {narrow}"))
        .await
        .expect("drop");
    let find = |name: String| {
        let Some(row) = rows.iter().find(|r| r.sequence == name) else {
            panic!("{name} not listed: {rows:#?}");
        };
        row
    };
    let row = find(format!("public.{serial}_id_seq"));
    assert_eq!(
        (row.feeds.as_str(), row.limited_by.as_str(), row.limit_value),
        (
            format!("{serial}.id").as_str(),
            "sequence",
            i64::from(i32::MAX)
        ),
        "{row:#?}"
    );
    assert!(row.pct_used >= 95.0, "{row:#?}");
    let row = find(format!("public.{narrow}_seq"));
    assert_eq!(
        (row.limited_by.as_str(), row.limit_value),
        ("integer column", i64::from(i32::MAX)),
        "the int4 column limits it, not the bigint sequence: {row:#?}"
    );
    assert!(row.pct_used >= 95.0, "{row:#?}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn vacuum_overdue_lists_a_table_autovacuum_skips() {
    let setup = setup_session().await;
    let table = unique("neverlight_pgtop_overdue");
    // 1000 rows analyzed: the threshold is 50 + 0.2 * 1000 = 250 dead.
    setup
        .batch_execute(&format!(
            "CREATE TABLE {table} (id int) WITH (autovacuum_enabled = false); \
             INSERT INTO {table} SELECT generate_series(1, 1000); \
             ANALYZE {table}; \
             DELETE FROM {table} WHERE id <= 500; \
             SELECT pg_stat_force_next_flush()"
        ))
        .await
        .expect("create");

    let name = format!("public.{table}");
    let db = neverlight_pgtop();
    let row = eventually("the table overdue", || async {
        let rows = db.vacuum_overdue().await.expect("vacuum_overdue");
        rows.into_iter().find(|r| r.table_name == name)
    })
    .await;
    setup
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .expect("drop");
    assert!(!row.autovacuum, "{row:#?}");
    assert_eq!(
        (row.dead_tuples, row.dead_threshold),
        (500, 250),
        "{row:#?}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn settings_not_in_effect_shows_a_pending_restart() {
    let setup = setup_session().await;
    // ALTER SYSTEM can't run in a transaction block: one statement a call.
    for sql in [
        "ALTER SYSTEM SET shared_buffers = '129MB'",
        "SELECT pg_reload_conf()",
    ] {
        setup.batch_execute(sql).await.expect(sql);
    }

    let db = neverlight_pgtop();
    let row = eventually("shared_buffers pending restart", || async {
        let rows = db
            .settings_not_in_effect()
            .await
            .expect("settings_not_in_effect");
        rows.into_iter()
            .find(|r| r.kind == "pending restart" && r.name == "shared_buffers")
    })
    .await;
    for sql in [
        "ALTER SYSTEM RESET shared_buffers",
        "SELECT pg_reload_conf()",
    ] {
        setup.batch_execute(sql).await.expect(sql);
    }
    assert!(row.detail.contains("129MB"), "{row:#?}");
    assert!(row.detail.contains("postgresql.auto.conf"), "{row:#?}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn checkpoint_stats_counts_a_requested_checkpoint() {
    let db = neverlight_pgtop();
    let requested = || async {
        let rows = db.checkpoint_stats().await.expect("checkpoint_stats");
        let Some(row) = rows.first() else {
            panic!("pg_stat_checkpointer has no row");
        };
        row.requested
    };
    let before = requested().await;
    setup_session()
        .await
        .batch_execute("CHECKPOINT")
        .await
        .expect("checkpoint");
    eventually("the checkpoint counted", || async {
        (requested().await > before).then_some(())
    })
    .await;
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn io_stats_counts_a_client_backend_extending_a_table() {
    let db = neverlight_pgtop();
    let extends = || async {
        let rows = db.io_stats().await.expect("io_stats");
        rows.iter()
            .filter(|r| {
                r.backend_type == "client backend"
                    && r.object == "relation"
                    && r.context == "normal"
            })
            .map(|r| r.extends)
            .sum::<i64>()
    };
    let before = extends().await;
    let setup = setup_session().await;
    let table = unique("neverlight_pgtop_io");
    setup
        .batch_execute(&format!(
            "CREATE TABLE {table} (g int); \
             INSERT INTO {table} SELECT generate_series(1, 50000); \
             SELECT pg_stat_force_next_flush()"
        ))
        .await
        .expect("write");
    // A plain INSERT extends through shared buffers (context normal);
    // CREATE TABLE AS would use the bulkwrite ring.
    eventually("the extends counted", || async {
        (extends().await > before).then_some(())
    })
    .await;
    setup
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .expect("drop");
}

/// config_check judges the server's settings, not the limits neverlight-pgtop sets on
/// its own session at connect.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn config_check_flags_the_server_and_not_its_own_limits() {
    let setup = setup_session().await;
    for sql in [
        "ALTER SYSTEM SET synchronous_commit = off",
        "SELECT pg_reload_conf()",
    ] {
        setup.batch_execute(sql).await.expect(sql);
    }
    // A reload reaches a session at its next command; a new one at start.
    let db = neverlight_pgtop();
    let rows = db.config_check().await.expect("config_check");
    for sql in [
        "ALTER SYSTEM RESET synchronous_commit",
        "SELECT pg_reload_conf()",
    ] {
        setup.batch_execute(sql).await.expect(sql);
    }
    let row = |name: &str| {
        let Some(row) = rows.iter().find(|r| r.name == name) else {
            panic!("{name} not listed");
        };
        row.clone()
    };
    let sync = row("synchronous_commit");
    assert_eq!(
        (sync.current_value.as_str(), sync.severity.as_str()),
        ("off", "warn")
    );
    assert!(sync.note.contains("Sync commit off"), "{sync:?}");
    for own in ["statement_timeout", "idle_in_transaction_session_timeout"] {
        let r = row(own);
        assert_eq!(
            (r.source.as_str(), r.severity.as_str()),
            ("client", ""),
            "{r:?}"
        );
        assert!(r.note.contains("neverlight-pgtop"), "{r:?}");
    }
    // A remote configured with no statement timeout sends 0: still neverlight-pgtop's
    // own session, not a server without one.
    let unlimited = SessionLimits {
        statement_timeout_ms: 0,
        ..SessionLimits::default()
    };
    let rows = client(&remote("localhost", mode(SslMode::Prefer), unlimited))
        .config_check()
        .await
        .expect("config_check");
    let Some(r) = rows.iter().find(|r| r.name == "statement_timeout") else {
        panic!("statement_timeout not listed");
    };
    assert_eq!(
        (
            r.current_value.as_str(),
            r.source.as_str(),
            r.severity.as_str()
        ),
        ("0", "client", ""),
        "{r:?}"
    );
}
