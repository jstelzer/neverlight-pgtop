//! Configuration: not in effect, durability, autovacuum off, work_mem
//! against the host's memory.

use super::{advice, bytes, fact};
use crate::db::SettingProblem;
use crate::hunt::{Finding, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::{HuntMemory, HuntSettings};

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

/// Durability traded away, autovacuum switched off. full_page_writes is
/// `full_page_writes`'s: it depends on the storage.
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

/// Torn pages: full_page_writes off. Not on Aurora, whose storage
/// doesn't tear pages and runs with it off by design.
pub fn full_page_writes(row: &HuntSettings) -> Vec<Finding> {
    if row.full_page_writes != "off" {
        return Vec::new();
    }
    vec![fact(
        "configuration.durability",
        Severity::High,
        "full_page_writes is off",
        "setting full_page_writes".to_string(),
        &[("full_page_writes", row.full_page_writes.clone())],
        "A crash during a page write can leave a torn page that WAL replay can't repair.",
        "Turn full_page_writes on unless the storage guarantees atomic page writes.",
    )]
}

/// work_mem for every connection at once against the host's memory less
/// shared_buffers: one query can use work_mem per sort or hash, more than
/// once. Advice, and only where the remote says how much memory the host
/// has.
pub fn work_mem_overcommit(row: &HuntMemory, memory: i64, t: &Thresholds) -> Vec<Finding> {
    let all_at_once = row.work_mem_bytes.saturating_mul(row.max_connections);
    let available = (memory - row.shared_buffers_bytes).max(1);
    let ratio = all_at_once as f64 / available as f64;
    let severity = if ratio > t.overcommit_medium {
        Severity::Medium
    } else if ratio > t.overcommit_low {
        Severity::Low
    } else {
        return Vec::new();
    };
    vec![advice(
        "configuration.work_mem_overcommit",
        severity,
        "work_mem for every connection exceeds the host's memory",
        "setting work_mem".to_string(),
        &[
            ("work_mem", row.work_mem.clone()),
            ("max_connections", row.max_connections.to_string()),
            ("all_at_once", bytes(all_at_once)),
            ("host_memory", bytes(memory)),
            ("shared_buffers", row.shared_buffers.clone()),
            ("ratio", format!("{ratio:.1}")),
            (
                "hash_mem_multiplier",
                format!("{}", row.hash_mem_multiplier),
            ),
        ],
        "Rarely do all connections sort at once, but a burst that does (a connection storm, a bad plan everywhere) can run the host out of memory, and the OOM killer takes Postgres down with it.",
        "Lower max_connections (a pooler in front serves more clients with fewer), or raise work_mem only for the roles that need it.",
    )]
}
