//! Replication: slots and WAL archiving.

use super::{bytes, fact};
use crate::hunt::{Finding, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::{HuntArchiver, HuntSlots};

/// Slots: one lost or about to be, and one inactive and keeping WAL with
/// no cap on it.
pub fn slots(rows: &[HuntSlots], t: &Thresholds) -> Vec<Finding> {
    let mut found = Vec::new();
    for slot in rows {
        let object = format!("replication slot '{}'", slot.slot_name);
        let evidence = [
            ("type", slot.slot_type.clone()),
            ("active", slot.active.to_string()),
            ("wal_status", slot.wal_status.clone()),
            ("retained_wal", bytes(slot.retained_bytes)),
        ];
        match slot.wal_status.as_str() {
            "lost" => found.push(fact(
                "replication.slot_lost",
                Severity::Critical,
                "Replication slot lost its WAL",
                object.clone(),
                &evidence,
                "The WAL the slot's consumer needs is gone: that consumer can't resume from it.",
                "Rebuild the consumer (a standby, a logical subscriber) and drop the slot.",
            )),
            "unreserved" => found.push(fact(
                "replication.slot_lost",
                Severity::High,
                "Replication slot about to lose its WAL",
                object.clone(),
                &evidence,
                "The slot is past max_slot_wal_keep_size: the next checkpoint can remove WAL its consumer still needs.",
                "Get the consumer caught up now, or plan to rebuild it.",
            )),
            _ => {}
        }
        if !slot.active && slot.keep_limit_mb < 0 && slot.wal_status != "lost" {
            let severity = if slot.retained_bytes >= t.slot_retained_high_bytes {
                Severity::High
            } else {
                Severity::Medium
            };
            let mut evidence = evidence.to_vec();
            evidence.push(("max_slot_wal_keep_size", "-1".to_string()));
            found.push(fact(
                "replication.slot_unbounded_retention",
                severity,
                "Unbounded WAL retention",
                object,
                &evidence,
                "The slot can keep WAL until the disk fills: nothing caps it, and nothing is consuming it.",
                "Find out whether its consumer still exists; drop the slot if not. Set max_slot_wal_keep_size.",
            ));
        }
    }
    found
}

/// archive_command failing: WAL piles up until it succeeds.
pub fn archiver(row: &HuntArchiver) -> Vec<Finding> {
    if row.archive_mode == "off" || !row.failing {
        return Vec::new();
    }
    vec![fact(
        "replication.archive_failing",
        Severity::High,
        "WAL archiving is failing",
        "archive_command".to_string(),
        &[
            ("archive_mode", row.archive_mode.clone()),
            ("failed_count", row.failed_count.to_string()),
            ("last_failed_wal", row.last_failed_wal.clone()),
        ],
        "Every segment not yet archived stays in pg_wal until it is: the disk fills, and point-in-time recovery has a gap.",
        "Read the server log for archive_command's error and fix the command or its destination.",
    )]
}
