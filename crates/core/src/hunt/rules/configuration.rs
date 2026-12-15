//! Configuration: not in effect, durability, autovacuum off.

use super::fact;
use crate::db::SettingProblem;
use crate::hunt::{Finding, Severity};
use neverlight_pgtop_queries::queries::hunt::HuntSettings;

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
