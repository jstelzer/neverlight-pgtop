//! Each health query against the condition it exists to show: the test
//! creates the problem with a plain session, then checks pgtop's query
//! reports it.

use crate::common::*;
use std::time::Duration;
use tokio_postgres::Client;

/// Use up `n` transaction IDs, one autocommitted statement each.
async fn burn_xids(session: &Client, n: usize) {
    for _ in 0..n {
        session
            .batch_execute("SELECT txid_current()")
            .await
            .expect("burn an xid");
    }
}

async fn pid(session: &Client) -> i32 {
    session
        .query_one("SELECT pg_backend_pid()", &[])
        .await
        .expect("pid")
        .get(0)
}

/// Run `sql` on its own session in the background; it's expected to block.
async fn blocked(sql: String) -> (i32, tokio::task::JoinHandle<()>) {
    let session = setup_session().await;
    let pid = pid(&session).await;
    let task = tokio::spawn(async move {
        session
            .batch_execute(&sql)
            .await
            .expect("the blocked statement, once unblocked");
    });
    (pid, task)
}

/// Let blocked statements reach the lock queue.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(400)).await;
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn wraparound_risk_reports_the_oldest_table() {
    let setup = setup_session().await;
    let table = unique("pgtop_old");
    setup
        .batch_execute(&format!("CREATE TABLE {table} (id int)"))
        .await
        .expect("create");
    burn_xids(&setup, 300).await;
    // Freeze every other table, so this one is among the oldest.
    let others = setup
        .query(
            "SELECT c.oid::regclass::text FROM pg_class c \
             WHERE c.relkind IN ('r', 'm') AND c.relname <> $1",
            &[&table],
        )
        .await
        .expect("tables");
    for other in others {
        let name: String = other.get(0);
        setup
            .batch_execute(&format!("VACUUM (FREEZE, SKIP_LOCKED) {name}"))
            .await
            .expect("freeze");
    }

    let rows = pgtop().wraparound_risk().await.expect("wraparound_risk");
    let name = format!("public.{table}");
    let Some(row) = rows.iter().find(|r| r.kind == "table" && r.name == name) else {
        panic!("{name} isn't among the oldest tables: {rows:#?}");
    };
    assert!(row.xid_age >= 300, "xid_age {}", row.xid_age);
    assert!(
        rows.iter()
            .any(|r| r.kind == "database" && r.name == "postgres"),
        "{rows:#?}"
    );
    setup
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .expect("drop");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn replication_slots_shows_an_inactive_slot_keeping_wal() {
    let setup = setup_session().await;
    let slot = unique("pgtop_slot");
    setup
        .execute(
            "SELECT pg_create_physical_replication_slot($1, true)",
            &[&slot],
        )
        .await
        .expect("create slot");
    let table = unique("pgtop_wal");
    setup
        .batch_execute(&format!(
            "CREATE TABLE {table} AS SELECT g FROM generate_series(1, 20000) g; \
             DROP TABLE {table}; SELECT pg_switch_wal()"
        ))
        .await
        .expect("write WAL");

    let rows = pgtop()
        .replication_slots()
        .await
        .expect("replication_slots");
    setup
        .execute("SELECT pg_drop_replication_slot($1)", &[&slot])
        .await
        .expect("drop slot");
    let Some(row) = rows.iter().find(|r| r.slot_name == slot) else {
        panic!("{slot} not listed: {rows:#?}");
    };
    assert!(!row.active, "{row:#?}");
    assert!(row.retained_bytes > 0, "{row:#?}");
    assert_eq!(row.slot_type, "physical");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn xmin_horizon_names_the_snapshot_holding_it_back() {
    let holder = setup_session().await;
    let holder_pid = pid(&holder).await;
    holder
        .batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ; SELECT 1")
        .await
        .expect("take a snapshot");
    burn_xids(&setup_session().await, 50).await;

    let rows = pgtop().xmin_horizon().await.expect("xmin_horizon");
    holder.batch_execute("COMMIT").await.expect("release");
    let Some(row) = rows.first() else {
        panic!("no holders listed");
    };
    assert_eq!(
        (row.kind.as_str(), row.holder.as_str()),
        ("backend", holder_pid.to_string().as_str()),
        "{rows:#?}"
    );
    assert!(row.xmin_age >= 50, "{row:#?}");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn prepared_xacts_lists_an_orphaned_transaction() {
    let setup = setup_session().await;
    let gid = unique("pgtop_gid");
    let table = unique("pgtop_prepared");
    setup
        .batch_execute(&format!(
            "BEGIN; CREATE TABLE {table} (id int); PREPARE TRANSACTION '{gid}'"
        ))
        .await
        .expect("prepare");

    let db = pgtop();
    let prepared = db.prepared_xacts().await.expect("prepared_xacts");
    let horizon = db.xmin_horizon().await.expect("xmin_horizon");
    setup
        .batch_execute(&format!("ROLLBACK PREPARED '{gid}'"))
        .await
        .expect("roll back");

    let Some(row) = prepared.iter().find(|r| r.gid == gid) else {
        panic!("{gid} not listed: {prepared:#?}");
    };
    assert_eq!(
        (row.owner.as_str(), row.database.as_str()),
        ("postgres", "postgres")
    );
    assert!(
        horizon
            .iter()
            .any(|h| h.kind == "prepared xact" && h.holder == gid),
        "the prepared transaction isn't among the xmin holders: {horizon:#?}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn wait_events_shows_a_backend_waiting_on_a_lock() {
    let holder = setup_session().await;
    let table = unique("pgtop_wait");
    holder
        .batch_execute(&format!("CREATE TABLE {table} (id int)"))
        .await
        .expect("create");
    holder
        .batch_execute(&format!(
            "BEGIN; LOCK TABLE {table} IN ACCESS EXCLUSIVE MODE"
        ))
        .await
        .expect("hold the lock");
    let (_, waiter) = blocked(format!("SELECT count(*) FROM {table}")).await;
    settle().await;

    let rows = pgtop().wait_events().await.expect("wait_events");
    holder
        .batch_execute(&format!("COMMIT; DROP TABLE {table}"))
        .await
        .ok();
    waiter.await.expect("waiter");
    assert!(
        rows.iter()
            .any(|r| r.wait_event_type == "Lock" && r.wait_event == "relation" && r.backends >= 1),
        "no backend waiting on a relation lock: {rows:#?}"
    );
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn blocking_chains_follows_the_queue_behind_ddl() {
    // A long reader; DDL waiting for it; a second reader queued behind the
    // DDL. The second reader is blocked by the DDL, not by the first
    // reader, whose lock it doesn't conflict with.
    let table = unique("pgtop_chain");
    let reader = setup_session().await;
    let reader_pid = pid(&reader).await;
    reader
        .batch_execute(&format!("CREATE TABLE {table} (id int)"))
        .await
        .expect("create");
    reader
        .batch_execute(&format!("BEGIN; SELECT count(*) FROM {table}"))
        .await
        .expect("reader");
    let (ddl_pid, ddl) = blocked(format!("ALTER TABLE {table} ADD COLUMN x int")).await;
    settle().await;
    let (queued_pid, queued) = blocked(format!("SELECT count(*) FROM {table}")).await;
    settle().await;

    let rows = pgtop().blocking_chains().await.expect("blocking_chains");
    reader.batch_execute("COMMIT").await.expect("release");
    ddl.await.expect("ddl");
    queued.await.expect("queued reader");
    reader
        .batch_execute(&format!("DROP TABLE {table}"))
        .await
        .ok();

    let pairs: Vec<(i32, i32)> = rows
        .iter()
        .map(|r| (r.waiting_pid, r.blocking_pid))
        .collect();
    assert!(
        pairs.contains(&(ddl_pid, reader_pid)),
        "DDL <- reader missing: {rows:#?}"
    );
    assert!(
        pairs.contains(&(queued_pid, ddl_pid)),
        "queued reader <- DDL missing: {rows:#?}"
    );
    assert!(
        !pairs.contains(&(queued_pid, reader_pid)),
        "queued reader <- reader: their locks don't conflict: {rows:#?}"
    );
}
