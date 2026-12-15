//! Schema: sequences near their limit, foreign keys without an index,
//! indexes that add nothing.

use super::{advice, bytes, fact};
use crate::db::SequencesNearLimit;
use crate::hunt::{Finding, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::{HuntFkUnindexed, HuntIndexOverlap};

/// Sequences running out: past the limit, inserts fail.
pub fn sequences(rows: &[SequencesNearLimit], t: &Thresholds) -> Vec<Finding> {
    rows.iter()
        .filter_map(|row| {
            let severity = if row.pct_used >= t.sequence_critical_pct {
                Severity::Critical
            } else if row.pct_used >= t.sequence_high_pct {
                Severity::High
            } else if row.pct_used >= t.sequence_medium_pct {
                Severity::Medium
            } else {
                return None;
            };
            Some(fact(
                "schema.sequence_exhaustion",
                severity,
                "Sequence running out",
                format!("sequence {}", row.sequence),
                &[
                    ("pct_used", format!("{:.1}", row.pct_used)),
                    ("last_value", row.last_value.to_string()),
                    ("limit", row.limit_value.to_string()),
                    ("limited_by", row.limited_by.clone()),
                    ("feeds", row.feeds.clone()),
                ],
                "At the limit every insert that takes a value from it fails.",
                "Widen the column and the sequence (int4 to int8) before it runs out, or cycle it if the values allow.",
            ))
        })
        .collect()
}

/// Foreign keys with no index on the referencing side. Advice: what it
/// costs depends on how often referenced rows are deleted or their keys
/// change, which the statistics can't tell apart from other updates.
pub fn fk_unindexed(rows: &[HuntFkUnindexed], t: &Thresholds) -> Vec<Finding> {
    rows.iter()
        .filter_map(|row| {
            let severity = if row.table_bytes >= t.fk_medium_bytes {
                Severity::Medium
            } else if row.table_bytes >= t.fk_min_bytes {
                Severity::Low
            } else {
                return None;
            };
            Some(advice(
                "schema.fk_unindexed",
                severity,
                "Foreign key without an index",
                format!("foreign key {} on {}", row.constraint_name, row.table_name),
                &[
                    ("columns", row.columns.clone()),
                    ("references", row.referenced_table.clone()),
                    ("table_size", bytes(row.table_bytes)),
                    (
                        "referenced_updates_and_deletes",
                        row.referenced_changes.to_string(),
                    ),
                ],
                "Deleting a referenced row, or changing its key, scans this whole table for references, under a lock that blocks writes to them.",
                "CREATE INDEX CONCURRENTLY on the referencing columns, unless referenced rows are never deleted and their keys never change.",
            ))
        })
        .collect()
}

/// Indexes another index already covers: the same definition twice (a
/// fact: the copy protects nothing and every write pays for it), or a
/// btree whose columns lead another's (advice: the shorter one can still
/// be the cheaper read).
pub fn index_overlap(rows: &[HuntIndexOverlap], t: &Thresholds) -> Vec<Finding> {
    rows.iter()
        .map(|row| {
            let object = format!("index {} on {}", row.dropped, row.table_name);
            let evidence = [
                ("covered_by", row.kept.clone()),
                ("size", bytes(row.dropped_bytes)),
                ("scans", row.dropped_scans.to_string()),
                ("backs_a_constraint", row.dropped_constrained.to_string()),
                ("definition", row.dropped_definition.clone()),
                ("covered_by_definition", row.kept_definition.clone()),
            ];
            if row.overlap == "duplicate" {
                fact(
                    "schema.index_duplicate",
                    if row.dropped_bytes >= t.index_large_bytes {
                        Severity::Medium
                    } else {
                        Severity::Low
                    },
                    "Duplicate index",
                    object,
                    &evidence,
                    "Every write maintains both copies, and both take memory and WAL; no query needs the second.",
                    "DROP INDEX CONCURRENTLY the copy. If it backs a constraint, drop the constraint instead, once nothing depends on it.",
                )
            } else {
                advice(
                    "schema.index_redundant",
                    Severity::Low,
                    "Index covered by a longer one",
                    object,
                    &evidence,
                    "The longer index serves the same lookups; this one costs every write for the reads it makes slightly cheaper.",
                    "If its scans are few, DROP INDEX CONCURRENTLY it and watch the queries that used it.",
                )
            }
        })
        .collect()
}
