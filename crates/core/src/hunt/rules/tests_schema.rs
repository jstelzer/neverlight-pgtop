//! Phase 2's rules (#80) against canned rows: foreign keys without an
//! index, indexes that add nothing, autovacuum thresholds no table reaches.

use super::*;
use crate::hunt::{Finding, Kind, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::{
    HuntAutovacuumThresholds, HuntFkUnindexed, HuntIndexOverlap,
};

fn t() -> Thresholds {
    Thresholds::default()
}

fn judged(found: &[Finding]) -> Vec<(&'static str, Severity, Kind)> {
    found.iter().map(|f| (f.rule, f.severity, f.kind)).collect()
}

fn evidence<'a>(f: &'a Finding, name: &str) -> &'a str {
    f.evidence
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.value.as_str())
        .unwrap_or_else(|| panic!("no {name} in {f:#?}"))
}

fn fk(table_bytes: i64) -> HuntFkUnindexed {
    HuntFkUnindexed {
        constraint_name: "orders_customer_id_fkey".into(),
        table_name: "orders".into(),
        referenced_table: "customers".into(),
        columns: "customer_id".into(),
        table_bytes,
        referenced_changes: 42,
    }
}

#[test]
fn foreign_keys_without_an_index_are_advice_by_the_tables_size() {
    let mib = 1 << 20;
    assert!(fk_unindexed(&[fk(mib - 1)], &t()).is_empty(), "tiny");
    assert_eq!(
        judged(&fk_unindexed(&[fk(mib)], &t())),
        [("schema.fk_unindexed", Severity::Low, Kind::Advice)]
    );
    let found = fk_unindexed(&[fk(100 * mib)], &t());
    assert_eq!(
        judged(&found),
        [("schema.fk_unindexed", Severity::Medium, Kind::Advice)]
    );
    assert_eq!(evidence(&found[0], "columns"), "customer_id");
    assert_eq!(evidence(&found[0], "references"), "customers");
    assert_eq!(evidence(&found[0], "table_size"), "100.0 MiB");
    assert_eq!(evidence(&found[0], "referenced_updates_and_deletes"), "42");
    assert!(found[0].object.contains("orders_customer_id_fkey"));
}

fn overlap(kind: &str, bytes: i64) -> HuntIndexOverlap {
    covered_by(kind, bytes, "orders_customer_created_idx")
}

fn covered_by(kind: &str, bytes: i64, kept: &str) -> HuntIndexOverlap {
    HuntIndexOverlap {
        overlap: kind.into(),
        table_name: "orders".into(),
        dropped: "orders_customer_idx".into(),
        kept: kept.into(),
        dropped_definition: "CREATE INDEX orders_customer_idx ...".into(),
        kept_definition: format!("CREATE INDEX {kept} ..."),
        dropped_bytes: bytes,
        dropped_scans: 7,
        dropped_constrained: false,
    }
}

#[test]
fn a_duplicate_is_a_fact_and_a_prefix_is_advice() {
    let gib = 1 << 30;
    assert_eq!(
        judged(&index_overlap(&[overlap("duplicate", gib - 1)], &t())),
        [("schema.index_duplicate", Severity::Low, Kind::Fact)]
    );
    assert_eq!(
        judged(&index_overlap(&[overlap("duplicate", gib)], &t())),
        [("schema.index_duplicate", Severity::Medium, Kind::Fact)]
    );
    let found = index_overlap(&[overlap("prefix", 10 * gib)], &t());
    assert_eq!(
        judged(&found),
        [("schema.index_redundant", Severity::Low, Kind::Advice)]
    );
    assert!(found[0].object.contains("orders_customer_idx"));
    assert_eq!(
        evidence(&found[0], "covered_by"),
        "orders_customer_created_idx"
    );
    assert_eq!(evidence(&found[0], "scans"), "7");
}

#[test]
fn an_index_covered_twice_is_one_finding_naming_both() {
    let rows = [
        covered_by("prefix", 1, "orders_customer_created_idx"),
        covered_by("prefix", 1, "orders_customer_status_idx"),
    ];
    let found = index_overlap(&rows, &t());
    assert_eq!(
        judged(&found),
        [("schema.index_redundant", Severity::Low, Kind::Advice)]
    );
    assert_eq!(
        evidence(&found[0], "covered_by"),
        "orders_customer_created_idx, orders_customer_status_idx"
    );
    assert_eq!(
        evidence(&found[0], "covered_by_definition"),
        "CREATE INDEX orders_customer_created_idx ...; CREATE INDEX orders_customer_status_idx ..."
    );
}

#[test]
fn a_copy_that_also_leads_a_longer_index_is_a_duplicate() {
    let rows = [
        covered_by("prefix", 1, "orders_customer_created_idx"),
        covered_by("duplicate", 1, "orders_customer_idx1"),
    ];
    let found = index_overlap(&rows, &t());
    assert_eq!(
        judged(&found),
        [("schema.index_duplicate", Severity::Low, Kind::Fact)]
    );
    assert_eq!(evidence(&found[0], "covered_by"), "orders_customer_idx1");
}

/// 10,000 live rows; the server's defaults: 50 + 0.2 × rows to vacuum,
/// 50 + 0.1 × rows to analyze.
fn thresholds(vacuum_scale: f64, analyze_scale: f64, dead: i64) -> HuntAutovacuumThresholds {
    HuntAutovacuumThresholds {
        table_name: "public.events".into(),
        options: "autovacuum_vacuum_scale_factor=2".into(),
        live_rows: 10_000.0,
        dead_rows: dead,
        changed_since_analyze: 0,
        vacuum_threshold: 50.0,
        vacuum_scale_factor: vacuum_scale,
        analyze_threshold: 50.0,
        analyze_scale_factor: analyze_scale,
        insert_threshold: 1000.0,
        default_vacuum_threshold: 50.0,
        default_vacuum_scale_factor: 0.2,
        default_analyze_threshold: 50.0,
        default_analyze_scale_factor: 0.1,
    }
}

#[test]
fn autovacuum_thresholds_above_the_tables_size() {
    // 50 + 0.5 × 10,000 is within the table: tuned, not unreachable.
    assert!(autovacuum_thresholds(&[thresholds(0.5, 0.1, 0)], &t()).is_empty());
    let found = autovacuum_thresholds(&[thresholds(2.0, 0.1, 0)], &t());
    assert_eq!(
        judged(&found),
        [("vacuum.autovacuum_unreachable", Severity::Low, Kind::Fact)]
    );
    assert_eq!(evidence(&found[0], "for"), "vacuum");
    assert_eq!(evidence(&found[0], "triggers_at"), "20050");
    assert_eq!(evidence(&found[0], "server_default_triggers_at"), "2050");
    // Dead rows already past where the defaults would have vacuumed.
    assert_eq!(
        judged(&autovacuum_thresholds(&[thresholds(2.0, 0.1, 2050)], &t())),
        [(
            "vacuum.autovacuum_unreachable",
            Severity::Medium,
            Kind::Fact
        )]
    );
    // Analyze judged the same way, on its own.
    let found = autovacuum_thresholds(&[thresholds(0.2, 5.0, 0)], &t());
    assert_eq!(found.len(), 1);
    assert_eq!(evidence(&found[0], "for"), "analyze");
}

#[test]
fn autovacuum_thresholds_skip_small_and_unanalyzed_tables_but_not_insert_off() {
    let small = HuntAutovacuumThresholds {
        live_rows: 999.0,
        ..thresholds(5.0, 5.0, 0)
    };
    assert!(autovacuum_thresholds(&[small], &t()).is_empty());
    let never_analyzed = HuntAutovacuumThresholds {
        live_rows: -1.0,
        ..thresholds(5.0, 5.0, 0)
    };
    assert!(autovacuum_thresholds(std::slice::from_ref(&never_analyzed), &t()).is_empty());
    let insert_off = HuntAutovacuumThresholds {
        insert_threshold: -1.0,
        ..never_analyzed
    };
    let found = autovacuum_thresholds(&[insert_off], &t());
    assert_eq!(
        judged(&found),
        [("vacuum.autovacuum_unreachable", Severity::Low, Kind::Fact)]
    );
    assert_eq!(found[0].title, "Insert-driven autovacuum off for a table");
}
