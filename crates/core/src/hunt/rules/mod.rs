//! Hunter mode's rules (#80): each turns one query's rows into findings.
//! Pure functions, no I/O (`just check-architecture` holds this folder
//! to that): every rule is tested with canned rows, and live against a broken
//! fixture (`tests/live/hunt.rs`).

mod configuration;
mod operations;
mod performance;
mod replication;
mod schema;
mod security;
mod vacuum;

pub use configuration::{full_page_writes, settings, settings_not_in_effect, work_mem_overcommit};
pub use operations::{invalid_indexes, prepared};
pub use performance::{checkpoint_pressure, temp_file_churn};
pub use replication::{archiver, slots};
pub use schema::{fk_unindexed, index_overlap, sequences};
pub use security::{definer_search_path, privileged_logins, public_create, public_grants};
pub use vacuum::{autovacuum_tables, autovacuum_thresholds, wraparound, xmin};

use super::{Evidence, Finding, Kind, Severity};

/// Where transaction IDs and multixacts wrap: 2^31 before the stop.
pub(super) const WRAPAROUND: f64 = 2_147_483_648.0;

pub(super) fn fact(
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

/// A finding that depends on the workload: `fact`'s, as advice. `--fail-on`
/// counts it only with `--fail-on-advice`.
pub(super) fn advice(
    rule: &'static str,
    severity: Severity,
    title: &'static str,
    object: String,
    evidence: &[(&str, String)],
    risk: &'static str,
    remediation: &'static str,
) -> Finding {
    Finding {
        kind: Kind::Advice,
        ..fact(rule, severity, title, object, evidence, risk, remediation)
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

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_performance;
#[cfg(test)]
mod tests_schema;
#[cfg(test)]
mod tests_security;
