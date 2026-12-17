//! Each rule against canned rows: found or not, at what severity, with
//! what evidence. The live tests (`tests/live/hunt.rs`) run the same rules
//! on broken fixtures.

use super::*;
use crate::db::{InvalidIndexes, SequencesNearLimit, SettingProblem, XminHorizon};
use crate::hunt::{Finding, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::{
    HuntArchiver, HuntAutovacuumOff, HuntPrepared, HuntSettings, HuntSlots, HuntWraparound,
};
use std::time::Duration;

fn t() -> Thresholds {
    Thresholds::default()
}

fn rules_of(found: &[Finding]) -> Vec<(&'static str, Severity)> {
    found.iter().map(|f| (f.rule, f.severity)).collect()
}

fn evidence<'a>(f: &'a Finding, name: &str) -> &'a str {
    f.evidence
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.value.as_str())
        .unwrap_or_else(|| panic!("no {name} in {f:#?}"))
}

fn slot(active: bool, status: &str, retained: i64, limit_mb: i64) -> HuntSlots {
    HuntSlots {
        slot_name: "migration_2024".into(),
        slot_type: "physical".into(),
        active,
        wal_status: status.into(),
        retained_bytes: retained,
        keep_limit_mb: limit_mb,
    }
}

#[test]
fn slots_inactive_and_uncapped_lost_or_about_to_be() {
    let gib = 1 << 30;
    let found = slots(&[slot(false, "extended", 47 * gib, -1)], &t());
    assert_eq!(
        rules_of(&found),
        [("replication.slot_unbounded_retention", Severity::High)]
    );
    assert_eq!(evidence(&found[0], "retained_wal"), "47.0 GiB");
    assert_eq!(found[0].object, "replication slot 'migration_2024'");
    assert_eq!(
        rules_of(&slots(&[slot(false, "reserved", 1024, -1)], &t())),
        [("replication.slot_unbounded_retention", Severity::Medium)]
    );
    assert!(
        slots(&[slot(true, "reserved", 47 * gib, -1)], &t()).is_empty(),
        "active"
    );
    assert!(
        slots(&[slot(false, "reserved", 47 * gib, 1024)], &t()).is_empty(),
        "capped"
    );
    assert_eq!(
        rules_of(&slots(&[slot(true, "lost", 0, 1024)], &t())),
        [("replication.slot_lost", Severity::Critical)]
    );
    assert_eq!(
        rules_of(&slots(&[slot(true, "unreserved", 0, 1024)], &t())),
        [("replication.slot_lost", Severity::High)]
    );
}

#[test]
fn archiving_failing_only_when_on_and_failing() {
    let row = |mode: &str, failing| HuntArchiver {
        archive_mode: mode.into(),
        failed_count: 3,
        failing,
        last_failed_wal: "000000010000000000000003".into(),
    };
    assert_eq!(
        rules_of(&archiver(&row("on", true))),
        [("replication.archive_failing", Severity::High)]
    );
    assert!(archiver(&row("on", false)).is_empty());
    assert!(archiver(&row("off", true)).is_empty());
}

#[test]
fn wraparound_overdue_is_high_and_near_the_stop_is_critical() {
    let row = |xid_age, mxid_age| HuntWraparound {
        kind: "database".into(),
        name: "app".into(),
        xid_age,
        mxid_age,
        freeze_max: 200_000_000,
        mxid_freeze_max: 400_000_000,
    };
    assert!(
        wraparound(&[row(250_000_000, 0)], &t()).is_empty(),
        "within 1.5×"
    );
    assert_eq!(
        rules_of(&wraparound(&[row(350_000_000, 0)], &t())),
        [("vacuum.wraparound", Severity::High)]
    );
    let found = wraparound(&[row(1_200_000_000, 700_000_000)], &t());
    assert_eq!(
        rules_of(&found),
        [
            ("vacuum.wraparound", Severity::Critical),
            ("vacuum.wraparound", Severity::High)
        ]
    );
    assert_eq!(evidence(&found[1], "kind"), "multixact");
}

#[test]
fn xmin_held_by_age() {
    let row = |age| XminHorizon {
        kind: "slot xmin".into(),
        holder: "old_standby".into(),
        xmin_age: age,
        detail: "physical".into(),
    };
    assert!(xmin(&[row(9_999_999)], &t()).is_empty());
    assert_eq!(
        rules_of(&xmin(&[row(10_000_000), row(100_000_000)], &t())),
        [
            ("vacuum.xmin_held", Severity::Medium),
            ("vacuum.xmin_held", Severity::High)
        ]
    );
}

#[test]
fn prepared_transactions_by_how_long_they_have_waited() {
    let row = |secs: f64| HuntPrepared {
        gid: "tx-1".into(),
        owner: "app".into(),
        database: "app".into(),
        age_seconds: secs,
        xid_age: 10,
    };
    assert!(prepared(&[row(299.0)], &t()).is_empty());
    let found = prepared(&[row(300.0), row(7_200.0)], &t());
    assert_eq!(
        rules_of(&found),
        [
            ("operations.prepared_xact_stale", Severity::Medium),
            ("operations.prepared_xact_stale", Severity::High)
        ]
    );
    assert_eq!(evidence(&found[1], "prepared_for"), "2h 0m");
    let quick = Thresholds {
        prepared_medium: Duration::ZERO,
        ..t()
    };
    assert_eq!(
        prepared(&[row(1.0)], &quick).len(),
        1,
        "thresholds are honoured"
    );
}

#[test]
fn invalid_indexes_not_being_built() {
    let row = |maintained, building: &str| InvalidIndexes {
        index: "public.orders_email_key".into(),
        on_table: "public.orders".into(),
        size_bytes: 8192,
        size: "8192 bytes".into(),
        maintained,
        building: building.into(),
        definition: "CREATE UNIQUE INDEX ...".into(),
    };
    assert_eq!(
        rules_of(&invalid_indexes(&[row(true, ""), row(false, "")])),
        [
            ("operations.invalid_index", Severity::High),
            ("operations.invalid_index", Severity::Medium)
        ]
    );
    assert!(
        invalid_indexes(&[row(true, "building index")]).is_empty(),
        "still building"
    );
}

#[test]
fn configuration_not_in_effect_and_what_couldnt_be_read() {
    let row = |kind: &str, name: &str| SettingProblem {
        kind: kind.into(),
        name: name.into(),
        current_value: "128MB".into(),
        detail: "needs superuser or EXECUTE on x".into(),
    };
    let (found, gaps) = settings_not_in_effect(&[
        row("pending restart", "shared_buffers"),
        row("rejected setting", "work_mem"),
        row("not checked", "pg_hba_file_rules()"),
    ]);
    assert_eq!(
        rules_of(&found),
        [
            ("configuration.not_in_effect", Severity::Medium),
            ("configuration.not_in_effect", Severity::High)
        ]
    );
    assert_eq!(
        gaps,
        ["pg_hba_file_rules(): needs superuser or EXECUTE on x"]
    );
}

#[test]
fn sequences_by_how_much_is_used() {
    let row = |pct| SequencesNearLimit {
        sequence: "public.orders_id_seq".into(),
        feeds: "orders.id".into(),
        limited_by: "integer column".into(),
        last_value: 2_000_000_000,
        limit_value: 2_147_483_647,
        pct_used: pct,
    };
    assert!(sequences(&[row(74.9)], &t()).is_empty());
    let unfed = SequencesNearLimit {
        feeds: String::new(),
        ..row(99.0)
    };
    let found = sequences(&[unfed], &t());
    assert!(
        found[0].evidence.iter().all(|e| e.name != "feeds"),
        "empty evidence is left out: {found:#?}"
    );
    assert_eq!(
        rules_of(&sequences(&[row(75.0), row(90.0), row(98.0)], &t())),
        [
            ("schema.sequence_exhaustion", Severity::Medium),
            ("schema.sequence_exhaustion", Severity::High),
            ("schema.sequence_exhaustion", Severity::Critical)
        ]
    );
}

#[test]
fn durability_and_autovacuum_settings() {
    let safe = HuntSettings {
        fsync: "on".into(),
        full_page_writes: "on".into(),
        synchronous_commit: "on".into(),
        autovacuum: "on".into(),
        track_counts: "on".into(),
    };
    assert!(settings(&safe).is_empty());
    let unsafe_ = HuntSettings {
        fsync: "off".into(),
        full_page_writes: "off".into(),
        synchronous_commit: "off".into(),
        autovacuum: "off".into(),
        track_counts: "off".into(),
    };
    let found = settings(&unsafe_);
    assert_eq!(
        rules_of(&found),
        [
            ("configuration.durability", Severity::Critical),
            ("configuration.durability", Severity::Medium),
            ("vacuum.autovacuum_off", Severity::High),
            ("vacuum.autovacuum_off", Severity::High)
        ]
    );
    assert_eq!(evidence(&found[0], "fsync"), "off");
    assert!(full_page_writes(&safe).is_empty());
    let torn = full_page_writes(&unsafe_);
    assert_eq!(
        rules_of(&torn),
        [("configuration.durability", Severity::High)]
    );
    assert_eq!(evidence(&torn[0], "full_page_writes"), "off");
    let local = HuntSettings {
        synchronous_commit: "local".into(),
        ..safe
    };
    assert!(
        settings(&local).is_empty(),
        "local still waits for the local flush"
    );
}

#[test]
fn tables_with_autovacuum_off() {
    let found = autovacuum_tables(&[HuntAutovacuumOff {
        table_name: "public.events".into(),
        part: "toast".into(),
    }]);
    assert_eq!(
        rules_of(&found),
        [("vacuum.autovacuum_off", Severity::Medium)]
    );
    assert_eq!(evidence(&found[0], "autovacuum_enabled"), "false (toast)");
}

#[test]
fn sizes_and_durations_read_at_a_glance() {
    assert_eq!(bytes(512), "512 B");
    assert_eq!(bytes(50_700_000_000), "47.2 GiB");
    assert_eq!(duration(42.0), "42s");
    assert_eq!(duration(3_900.0), "1h 5m");
    assert_eq!(duration(200_000.0), "2d 7h");
}
