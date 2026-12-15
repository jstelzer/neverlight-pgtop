//! Vacuum: wraparound, the xmin horizon, autovacuum switched off.

use super::{WRAPAROUND, fact};
use crate::db::XminHorizon;
use crate::hunt::{Finding, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::{
    HuntAutovacuumOff, HuntAutovacuumThresholds, HuntWraparound,
};

/// Transaction ID and multixact age: near the stop, or past the point
/// where autovacuum should have frozen it and hasn't.
pub fn wraparound(rows: &[HuntWraparound], t: &Thresholds) -> Vec<Finding> {
    let mut found = Vec::new();
    for row in rows {
        for (what, age, freeze_max) in [
            ("transaction ID", row.xid_age, row.freeze_max),
            ("multixact", row.mxid_age, row.mxid_freeze_max),
        ] {
            let pct = 100.0 * age as f64 / WRAPAROUND;
            let overdue = age as f64 > freeze_max as f64 * t.freeze_overdue_factor;
            let severity = if pct >= t.wraparound_critical_pct {
                Severity::Critical
            } else if overdue {
                Severity::High
            } else {
                continue;
            };
            found.push(fact(
                "vacuum.wraparound",
                severity,
                if what == "multixact" {
                    "Multixact age nearing wraparound"
                } else {
                    "Transaction ID age nearing wraparound"
                },
                format!("{} '{}'", row.kind, row.name),
                &[
                    ("kind", what.to_string()),
                    ("age", age.to_string()),
                    ("pct_of_wraparound", format!("{pct:.1}")),
                    ("autovacuum_freeze_max_age", freeze_max.to_string()),
                ],
                "At the wraparound limit the server stops taking writes until it's vacuumed in single-user mode.",
                "Find what keeps it from being frozen (vacuum.xmin_held, a long transaction, a slot), then VACUUM (FREEZE) it.",
            ));
        }
    }
    found
}

/// Whatever holds the xmin horizon back: vacuum can't remove dead rows
/// newer than it, or freeze past it.
pub fn xmin(rows: &[XminHorizon], t: &Thresholds) -> Vec<Finding> {
    rows.iter()
        .filter_map(|row| {
            let severity = if row.xmin_age >= t.xmin_high_age {
                Severity::High
            } else if row.xmin_age >= t.xmin_medium_age {
                Severity::Medium
            } else {
                return None;
            };
            Some(fact(
                "vacuum.xmin_held",
                severity,
                "Xmin horizon held back",
                format!("{} {}", row.kind, row.holder),
                &[
                    ("xmin_age", row.xmin_age.to_string()),
                    ("detail", row.detail.clone()),
                ],
                "Vacuum can't remove dead rows newer than this, so tables and indexes bloat, and freezing stalls toward wraparound.",
                "End the transaction, resolve the prepared transaction, or drop or advance the slot holding it.",
            ))
        })
        .collect()
}

/// Tables with autovacuum switched off.
pub fn autovacuum_tables(rows: &[HuntAutovacuumOff]) -> Vec<Finding> {
    rows.iter()
        .map(|row| {
            fact(
                "vacuum.autovacuum_off",
                Severity::Medium,
                "Autovacuum off for a table",
                format!("table {}", row.table_name),
                &[("autovacuum_enabled", format!("false ({})", row.part))],
                "Its dead rows pile up and it's frozen only by the anti-wraparound vacuum, at a time of the server's choosing.",
                "Reset the storage parameter (ALTER TABLE ... RESET (autovacuum_enabled)) and tune thresholds instead.",
            )
        })
        .collect()
}

/// Tables whose own thresholds keep autovacuum from ever getting to them:
/// it vacuums (or analyzes) only once more rows have changed than the
/// table holds, or never for inserts. Medium once the changed rows already
/// pass where the server's defaults would have acted.
pub fn autovacuum_thresholds(rows: &[HuntAutovacuumThresholds], t: &Thresholds) -> Vec<Finding> {
    let mut found = Vec::new();
    for row in rows {
        let object = format!("table {}", row.table_name);
        let known = row.live_rows >= t.autovacuum_min_rows;
        for (what, threshold, scale, changed, default_threshold, default_scale) in [
            (
                "vacuum",
                row.vacuum_threshold,
                row.vacuum_scale_factor,
                row.dead_rows,
                row.default_vacuum_threshold,
                row.default_vacuum_scale_factor,
            ),
            (
                "analyze",
                row.analyze_threshold,
                row.analyze_scale_factor,
                row.changed_since_analyze,
                row.default_analyze_threshold,
                row.default_analyze_scale_factor,
            ),
        ] {
            let trigger = threshold + scale * row.live_rows;
            if !known || trigger <= row.live_rows {
                continue;
            }
            let default_trigger = default_threshold + default_scale * row.live_rows;
            let overdue = changed as f64 >= default_trigger;
            found.push(fact(
                "vacuum.autovacuum_unreachable",
                if overdue {
                    Severity::Medium
                } else {
                    Severity::Low
                },
                if what == "vacuum" {
                    "Autovacuum threshold above the table's size"
                } else {
                    "Autoanalyze threshold above the table's size"
                },
                object.clone(),
                &[
                    ("for", what.to_string()),
                    ("options", row.options.clone()),
                    ("live_rows", format!("{:.0}", row.live_rows)),
                    ("triggers_at", format!("{trigger:.0}")),
                    ("changed_rows", changed.to_string()),
                    ("server_default_triggers_at", format!("{default_trigger:.0}")),
                ],
                if what == "vacuum" {
                    "Autovacuum waits for more dead rows than the table has live ones: it bloats in between, and freezing is left to the anti-wraparound vacuum."
                } else {
                    "Autoanalyze waits for more changed rows than the table has: its statistics go stale and plans with them."
                },
                "Reset the table's thresholds (ALTER TABLE ... RESET (...)) or lower them below its row count.",
            ));
        }
        if row.insert_threshold < 0.0 {
            found.push(fact(
                "vacuum.autovacuum_unreachable",
                Severity::Low,
                "Insert-driven autovacuum off for a table",
                object,
                &[
                    ("options", row.options.clone()),
                    ("autovacuum_vacuum_insert_threshold", "-1".to_string()),
                ],
                "Rows only inserted are never vacuumed: no visibility map for index-only scans, and all of them frozen at once by the anti-wraparound vacuum.",
                "Reset autovacuum_vacuum_insert_threshold on the table.",
            ));
        }
    }
    found
}
