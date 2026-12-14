//! Hunter mode's rules (#80): each turns one query's rows into findings.
//! Pure functions, no I/O (`just check-architecture` holds this file to
//! that): every rule is tested with canned rows, and live against a broken
//! fixture (`tests/live/hunt.rs`).

use super::{Evidence, Finding, Kind, Severity, Thresholds};
use crate::db::{InvalidIndexes, SequencesNearLimit, SettingProblem, XminHorizon};
use pgtop_queries::queries::hunt::{
    HuntArchiver, HuntAutovacuumOff, HuntPrepared, HuntSettings, HuntSlots, HuntWraparound,
};

/// Where transaction IDs and multixacts wrap: 2^31 before the stop.
const WRAPAROUND: f64 = 2_147_483_648.0;

fn fact(
    rule: &'static str,
    severity: Severity,
    title: &'static str,
    object: String,
    evidence: &[(&str, String)],
    risk: &'static str,
    remediation: &'static str,
) -> Finding {
    Finding {
        rule,
        severity,
        kind: Kind::Fact,
        title,
        object,
        // An empty value says nothing (a sequence that feeds no column).
        evidence: evidence
            .iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, value)| Evidence {
                name: (*name).to_string(),
                value: value.clone(),
            })
            .collect(),
        risk,
        remediation,
    }
}

/// Bytes as a reader wants them: 47.2 GiB.
pub fn bytes(n: i64) -> String {
    let units = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = n as f64;
    let mut unit = 0;
    while value.abs() >= 1024.0 && unit + 1 < units.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{n} B")
    } else {
        format!("{value:.1} {}", units[unit])
    }
}

/// Seconds as a reader wants them: 2h 10m.
pub fn duration(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    match (s / 86_400, (s % 86_400) / 3600, (s % 3600) / 60) {
        (0, 0, 0) => format!("{s}s"),
        (0, 0, m) => format!("{m}m {}s", s % 60),
        (0, h, m) => format!("{h}h {m}m"),
        (d, h, _) => format!("{d}d {h}h"),
    }
}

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

/// Configuration not in effect, and what couldn't be read: the gaps.
pub fn settings_not_in_effect(rows: &[SettingProblem]) -> (Vec<Finding>, Vec<String>) {
    let mut found = Vec::new();
    let mut gaps = Vec::new();
    for row in rows {
        let (severity, title, risk) = match row.kind.as_str() {
            "not checked" => {
                gaps.push(format!("{}: {}", row.name, row.detail));
                continue;
            }
            "pending restart" => (
                Severity::Medium,
                "Setting waiting for a restart",
                "The configured value isn't the one running, and the next restart (a failover, a crash) changes it unannounced.",
            ),
            _ => (
                Severity::High,
                "Configuration line rejected",
                "The server ignored this line: the setting in effect isn't the one the file asks for.",
            ),
        };
        found.push(fact(
            "configuration.not_in_effect",
            severity,
            title,
            format!("{} {}", row.kind, row.name),
            &[
                ("current_value", row.current_value.clone()),
                ("detail", row.detail.clone()),
            ],
            risk,
            "Fix the line, or restart in a window you choose.",
        ));
    }
    (found, gaps)
}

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

/// Durability traded away, autovacuum switched off.
pub fn settings(row: &HuntSettings) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut push = |rule, severity, title, name: &str, value: &str, risk, remediation| {
        let evidence = [(name, value.to_string())];
        found.push(fact(
            rule,
            severity,
            title,
            format!("setting {name}"),
            &evidence,
            risk,
            remediation,
        ));
    };
    if row.fsync == "off" {
        push(
            "configuration.durability",
            Severity::Critical,
            "fsync is off",
            "fsync",
            &row.fsync,
            "A crash or power loss can corrupt the whole cluster, not just lose recent commits.",
            "Turn fsync on. Only a throwaway cluster can run without it.",
        );
    }
    if row.full_page_writes == "off" {
        push(
            "configuration.durability",
            Severity::High,
            "full_page_writes is off",
            "full_page_writes",
            &row.full_page_writes,
            "A crash during a page write can leave a torn page that WAL replay can't repair.",
            "Turn full_page_writes on unless the storage guarantees atomic page writes.",
        );
    }
    if row.synchronous_commit == "off" {
        push(
            "configuration.durability",
            Severity::Medium,
            "synchronous_commit is off",
            "synchronous_commit",
            &row.synchronous_commit,
            "A crash loses the last commits the client was told succeeded (up to 3 × wal_writer_delay).",
            "Make sure that loss is acceptable for every client of this server, or turn it back on.",
        );
    }
    if row.autovacuum == "off" {
        push(
            "vacuum.autovacuum_off",
            Severity::High,
            "Autovacuum is off",
            "autovacuum",
            &row.autovacuum,
            "Dead rows pile up and nothing freezes old ones until the anti-wraparound vacuum forces its way in.",
            "Turn autovacuum on; tune it per table instead of switching it off.",
        );
    }
    if row.track_counts == "off" {
        push(
            "vacuum.autovacuum_off",
            Severity::High,
            "track_counts is off",
            "track_counts",
            &row.track_counts,
            "Autovacuum decides what to vacuum from these counts: without them it does nothing but anti-wraparound work.",
            "Turn track_counts on.",
        );
    }
    found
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

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
