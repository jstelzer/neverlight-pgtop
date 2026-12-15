//! Performance: what the counters say about load the configuration makes
//! harder than it needs to be. Advice: whether it matters depends on the
//! workload, so each finding carries the window and settings it was
//! judged in.

use super::{advice, bytes, duration};
use crate::hunt::{Finding, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::{HuntCheckpoints, HuntTempFiles};

/// Checkpoints forced before their time: max_wal_size reached (or
/// CHECKPOINT run) instead of checkpoint_timeout passing.
pub fn checkpoint_pressure(row: &HuntCheckpoints, t: &Thresholds) -> Vec<Finding> {
    let total = row.timed + row.requested;
    if total < t.checkpoint_min {
        return Vec::new();
    }
    let pct = 100.0 * row.requested as f64 / total as f64;
    let severity = if pct >= t.checkpoint_medium_pct {
        Severity::Medium
    } else if pct >= t.checkpoint_low_pct {
        Severity::Low
    } else {
        return Vec::new();
    };
    vec![advice(
        "performance.checkpoint_pressure",
        severity,
        "Checkpoints forced before their time",
        "checkpointer".to_string(),
        &[
            ("requested", row.requested.to_string()),
            ("timed", row.timed.to_string()),
            ("requested_pct", format!("{pct:.0}")),
            ("since", row.since.clone()),
            ("max_wal_size", row.max_wal_size.clone()),
            ("checkpoint_timeout", row.checkpoint_timeout.clone()),
        ],
        "Each checkpoint writes every dirty buffer, and the first change to each page after it writes the whole page to WAL: more of them is more I/O and more WAL, in bursts. Requested ones also count CHECKPOINT commands and base backups.",
        "If WAL fills max_wal_size between timed checkpoints, raise max_wal_size (watch pg_wal's disk). Leave it if the requested ones are manual or backups.",
    )]
}

/// Sorts and hashes spilling to disk, per database, as a daily rate over
/// the statistics' window. A database never reset has no window: only a
/// total past `temp_unknown_window_bytes` is reported, as low, saying so.
pub fn temp_file_churn(rows: &[HuntTempFiles], t: &Thresholds) -> Vec<Finding> {
    rows.iter()
        .filter_map(|row| {
            let mut evidence = vec![
                ("temp_files", row.temp_files.to_string()),
                ("temp_bytes", bytes(row.temp_bytes)),
            ];
            let severity = if row.window_known && row.window_seconds > 0.0 {
                let per_day = row.temp_bytes as f64 * 86_400.0 / row.window_seconds;
                evidence.push(("per_day", bytes(per_day as i64)));
                evidence.push(("since", row.since.clone()));
                evidence.push(("window", duration(row.window_seconds)));
                if per_day >= t.temp_medium_per_day as f64 {
                    Severity::Medium
                } else if per_day >= t.temp_low_per_day as f64 {
                    Severity::Low
                } else {
                    return None;
                }
            } else if row.temp_bytes >= t.temp_unknown_window_bytes {
                evidence.push((
                    "since",
                    "unknown: statistics never reset, no rate".to_string(),
                ));
                Severity::Low
            } else {
                return None;
            };
            evidence.push(("work_mem", row.work_mem.clone()));
            evidence.push(("log_temp_files", row.log_temp_files.clone()));
            Some(advice(
                "performance.temp_file_churn",
                severity,
                "Queries spilling to temp files",
                format!("database {}", row.database_name),
                &evidence,
                "A sort or hash past work_mem writes to disk and reads it back: those queries run at disk speed, and the files compete with everything else's I/O.",
                "Find them (log_temp_files = 0 logs each with its query; pg_stat_statements' temp_blks_written), then fix the query or raise work_mem for that role or session rather than server-wide.",
            ))
        })
        .collect()
}
