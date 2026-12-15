//! Hunter mode's checks (#80) against fixtures broken on the test server:
//! the finding is there, and once the fixture is fixed, gone. Thresholds
//! that would take an hour to reach (a prepared transaction's age) are
//! lowered; the rules and queries are the real ones. Every object is named
//! uniquely: other tests run at once on the same server.

use crate::common::*;
use neverlight_pgtop_core::config::{SessionLimits, SslMode};
use neverlight_pgtop_core::db::DbClient;
use neverlight_pgtop_core::hunt::{Finding, Host, Report, Severity, Status, Thresholds};
use std::time::Duration;

pub fn thresholds() -> Thresholds {
    Thresholds {
        prepared_medium: Duration::ZERO,
        ..Thresholds::default()
    }
}

/// A hunt that knows the host's memory, or doesn't.
pub async fn hunt_on(db: &DbClient, host: &Host) -> Report {
    db.hunt(&thresholds(), host).await.expect("the hunt runs")
}

pub async fn hunt(db: &DbClient) -> Report {
    db.hunt(&thresholds(), &Host::default())
        .await
        .expect("the hunt runs")
}

pub fn found<'a>(report: &'a Report, rule: &str, object: &str) -> Option<&'a Finding> {
    report
        .findings
        .iter()
        .find(|f| f.rule == rule && f.object.contains(object))
}

pub fn no_errors(report: &Report) {
    let errors: Vec<_> = report
        .checks
        .iter()
        .filter(|c| c.status == Status::Error)
        .collect();
    assert!(errors.is_empty(), "checks failed: {errors:#?}");
}

/// Run fixture SQL, naming it if it fails. Never one with a password in
/// it: `login_role` creates roles.
pub async fn setup(sql: &str) {
    setup_session().await.batch_execute(sql).await.expect(sql);
}

/// A role neverlight-pgtop can log in as, in `member_of` if given.
async fn login_role(name: &str, member_of: Option<&str>) {
    let grant = member_of.map_or(String::new(), |role| format!(" IN ROLE {role}"));
    setup_session()
        .await
        .batch_execute(&format!(
            "CREATE ROLE {name} LOGIN PASSWORD '{}'{grant}",
            env("NEVERLIGHT_PGTOP_LIVE_PASSWORD")
        ))
        .await
        .expect("create role");
}

/// An inactive slot keeping WAL, with nothing capping it.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn an_abandoned_slot_is_found_until_dropped() {
    let slot = unique("hunt_slot");
    setup(&format!(
        "SELECT pg_create_physical_replication_slot('{slot}', true)"
    ))
    .await;
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!("SELECT pg_drop_replication_slot('{slot}')")).await;
    let fixed = hunt(&db).await;

    no_errors(&broken);
    let finding = found(&broken, "replication.slot_unbounded_retention", &slot);
    assert_eq!(
        finding.map(|f| f.severity),
        Some(Severity::Medium),
        "{broken:#?}"
    );
    assert!(found(&fixed, "replication.slot_unbounded_retention", &slot).is_none());
}

/// The test server's archive_command always fails (justfile).
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_failing_archive_command_is_found() {
    let db = neverlight_pgtop();
    // Something to archive, so the archiver has failed at least once.
    setup("SELECT pg_switch_wal()").await;
    let report = eventually("the archiver failing", || async {
        let report = hunt(&db).await;
        let failing = found(&report, "replication.archive_failing", "archive_command").is_some();
        failing.then_some(report)
    })
    .await;
    no_errors(&report);
}

/// A prepared transaction nobody finished, past the (lowered) threshold.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_forgotten_prepared_transaction_is_found_until_finished() {
    let gid = unique("hunt_gid");
    let table = unique("hunt_prepared");
    setup(&format!(
        "BEGIN; CREATE TABLE {table} (id int); PREPARE TRANSACTION '{gid}'"
    ))
    .await;
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!("ROLLBACK PREPARED '{gid}'")).await;
    let fixed = hunt(&db).await;

    assert!(
        found(&broken, "operations.prepared_xact_stale", &gid).is_some(),
        "{broken:#?}"
    );
    assert!(found(&fixed, "operations.prepared_xact_stale", &gid).is_none());
}

/// A failed CREATE UNIQUE INDEX CONCURRENTLY leaves an invalid index; one
/// failing on duplicates stops before it is maintained on writes (medium).
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn an_invalid_index_is_found_until_dropped() {
    let table = unique("hunt_invalid");
    let index = format!("{table}_key");
    setup(&format!(
        "CREATE TABLE {table} (id int); INSERT INTO {table} VALUES (1), (1)"
    ))
    .await;
    let failed = setup_session()
        .await
        .batch_execute(&format!(
            "CREATE UNIQUE INDEX CONCURRENTLY {index} ON {table} (id)"
        ))
        .await;
    assert!(failed.is_err(), "the duplicate should fail the build");
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!("DROP INDEX {index}")).await;
    let fixed = hunt(&db).await;
    setup(&format!("DROP TABLE {table}")).await;

    no_errors(&broken);
    let finding = found(&broken, "operations.invalid_index", &index);
    assert_eq!(
        finding.map(|f| f.severity),
        Some(Severity::Medium),
        "{broken:#?}"
    );
    assert!(found(&fixed, "operations.invalid_index", &index).is_none());
}

/// A sequence at 99 of its 100, and a table with autovacuum switched off.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_sequence_running_out_and_a_table_without_autovacuum_are_found() {
    let seq = unique("hunt_seq");
    let table = unique("hunt_novacuum");
    setup(&format!(
        "CREATE SEQUENCE {seq} MAXVALUE 100; SELECT setval('{seq}', 99); \
         CREATE TABLE {table} (id int) WITH (autovacuum_enabled = false)"
    ))
    .await;
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!("DROP SEQUENCE {seq}; DROP TABLE {table}")).await;
    let fixed = hunt(&db).await;

    no_errors(&broken);
    let sequence = found(&broken, "schema.sequence_exhaustion", &seq);
    assert_eq!(
        sequence.map(|f| f.severity),
        Some(Severity::Critical),
        "{broken:#?}"
    );
    assert!(found(&broken, "vacuum.autovacuum_off", &table).is_some());
    assert!(found(&fixed, "schema.sequence_exhaustion", &seq).is_none());
    assert!(found(&fixed, "vacuum.autovacuum_off", &table).is_none());
}

/// A role whose sessions run with synchronous_commit off: what the hunt's
/// session sees is what that role's clients get.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn synchronous_commit_off_is_found_for_the_role_that_has_it() {
    let role = unique("hunt_async");
    login_role(&role, Some("pg_monitor")).await;
    setup(&format!("ALTER ROLE {role} SET synchronous_commit = off")).await;
    let mut remote = remote("localhost", mode(SslMode::Prefer), SessionLimits::default());
    remote.user = role.clone();
    let db = client(&remote);
    let report = hunt(&db).await;
    drop(db);
    let unaffected = hunt(&neverlight_pgtop()).await;
    setup(&format!(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = '{role}'; \
         DROP ROLE {role}"
    ))
    .await;

    no_errors(&report);
    let finding = found(&report, "configuration.durability", "synchronous_commit");
    assert_eq!(
        finding.map(|f| f.severity),
        Some(Severity::Medium),
        "{report:#?}"
    );
    assert!(
        found(
            &unaffected,
            "configuration.durability",
            "synchronous_commit"
        )
        .is_none()
    );
}

/// As pg_monitor no check fails; as a role with only LOGIN, what it can't
/// see is reported as such, never passed over.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_limited_role_is_told_what_wasnt_checked() {
    let monitor = unique("hunt_monitor");
    let reader = unique("hunt_reader");
    login_role(&monitor, Some("pg_monitor")).await;
    login_role(&reader, None).await;
    let as_role = |user: &str| {
        let mut remote = remote("localhost", mode(SslMode::Prefer), SessionLimits::default());
        remote.user = user.to_string();
        client(&remote)
    };
    let (db_monitor, db_reader) = (as_role(&monitor), as_role(&reader));
    let monitored = hunt(&db_monitor).await;
    let limited = hunt(&db_reader).await;
    drop((db_monitor, db_reader));
    setup(&format!(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
         WHERE usename IN ('{monitor}', '{reader}'); DROP ROLE {monitor}; DROP ROLE {reader}"
    ))
    .await;

    no_errors(&monitored);
    no_errors(&limited);
    let status = |report: &Report, id: &str| {
        report
            .checks
            .iter()
            .find(|c| c.id == id)
            .map(|c| (c.status, c.notes.join("; ")))
    };
    assert!(matches!(
        status(&monitored, "xmin_horizon"),
        Some((Status::Checked, _))
    ));
    let Some((Status::Partial, why)) = status(&limited, "xmin_horizon") else {
        panic!("{limited:#?}");
    };
    assert!(why.contains("pg_read_all_stats"), "{why}");
    let Some((Status::Partial, why)) = status(&limited, "settings_not_in_effect") else {
        panic!("{limited:#?}");
    };
    assert!(why.contains("needs superuser or EXECUTE"), "{why}");
}
