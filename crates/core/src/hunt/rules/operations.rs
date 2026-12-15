//! Operational debt: prepared transactions, invalid indexes.

use super::{bytes, duration, fact};
use crate::db::InvalidIndexes;
use crate::hunt::{Finding, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::HuntPrepared;

/// Prepared transactions left behind: they hold locks and the xmin
/// horizon, across restarts.
pub fn prepared(rows: &[HuntPrepared], t: &Thresholds) -> Vec<Finding> {
    rows.iter()
        .filter_map(|row| {
            let severity = if row.age_seconds >= t.prepared_high.as_secs_f64() {
                Severity::High
            } else if row.age_seconds >= t.prepared_medium.as_secs_f64() {
                Severity::Medium
            } else {
                return None;
            };
            Some(fact(
                "operations.prepared_xact_stale",
                severity,
                "Forgotten prepared transaction",
                format!("prepared transaction '{}'", row.gid),
                &[
                    ("prepared_for", duration(row.age_seconds)),
                    ("owner", row.owner.clone()),
                    ("database", row.database.clone()),
                    ("xid_age", row.xid_age.to_string()),
                ],
                "It keeps its locks and holds the xmin horizon until someone commits or rolls it back, restarts included.",
                "Find its transaction manager; if it's gone, COMMIT PREPARED or ROLLBACK PREPARED it by gid.",
            ))
        })
        .collect()
}

/// Invalid indexes not being built: no read uses them; one still
/// maintained costs every write.
pub fn invalid_indexes(rows: &[InvalidIndexes]) -> Vec<Finding> {
    rows.iter()
        .filter(|row| row.building.is_empty())
        .map(|row| {
            fact(
                "operations.invalid_index",
                if row.maintained {
                    Severity::High
                } else {
                    Severity::Medium
                },
                "Invalid index",
                format!("index {} on {}", row.index, row.on_table),
                &[
                    ("size", bytes(row.size_bytes)),
                    ("maintained_on_writes", row.maintained.to_string()),
                    ("definition", row.definition.clone()),
                ],
                "Usually a failed CREATE INDEX CONCURRENTLY: no query uses it, and while maintained every write still pays for it. A unique one isn't the constraint it looks like.",
                "DROP INDEX CONCURRENTLY it, then build it again (REINDEX INDEX CONCURRENTLY, or CREATE INDEX CONCURRENTLY).",
            )
        })
        .collect()
}
