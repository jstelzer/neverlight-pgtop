//! Hunter mode (#80): instead of showing what the server is doing, look for
//! what will cause its next incident. Each check runs one query through the
//! pool, under the same session limits as monitoring, one at a time; its
//! rule (`rules.rs`, pure) turns the rows into findings. Every finding
//! carries its evidence, the risk and a remediation, as text: neverlight-pgtop never
//! applies one, and its sessions are read-only anyway.
//!
//! A check that needs a privilege the role lacks says so (`not_checked`,
//! or `partial` when only some objects were out of reach), never passes
//! silently. Thresholds are fixed defaults (`Thresholds::default`); tests
//! lower them to exercise a rule without waiting an hour.

pub mod rules;
mod run;

use serde::Serialize;
use std::time::Duration;

/// The JSON report's format: bumped when a field changes meaning or goes.
pub const SCHEMA: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::Low => "LOW",
            Severity::Medium => "MEDIUM",
            Severity::High => "HIGH",
            Severity::Critical => "CRITICAL",
        }
    }
}

/// A demonstrably bad state, or a judgement that depends on the workload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Fact,
    Advice,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    /// Stable: `<category>.<rule>`.
    pub rule: &'static str,
    pub severity: Severity,
    pub kind: Kind,
    pub title: &'static str,
    pub object: String,
    pub evidence: Vec<Evidence>,
    pub risk: &'static str,
    pub remediation: &'static str,
}

/// How a check went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Checked,
    /// Checked, but some objects needed a privilege the role lacks.
    Partial,
    NotChecked,
    /// Doesn't apply to this server (Aurora, say).
    NotApplicable,
    /// Its query failed.
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckReport {
    pub id: &'static str,
    pub title: &'static str,
    pub status: Status,
    /// What wasn't checked and why, or the error.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub schema: u32,
    pub server_version: String,
    pub database: String,
    pub in_recovery: bool,
    pub aurora: bool,
    pub checks: Vec<CheckReport>,
    /// Worst first.
    pub findings: Vec<Finding>,
}

impl Report {
    /// The report as JSON, in the format `schema` names.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Whether a finding is at `at` or worse: facts, and advice too if
    /// `advice`.
    pub fn fails(&self, at: Severity, advice: bool) -> bool {
        self.findings
            .iter()
            .any(|f| f.severity >= at && (f.kind == Kind::Fact || advice))
    }

    /// A check's query failed, or none could run: the hunt is incomplete.
    pub fn incomplete(&self) -> bool {
        let ran = |c: &&CheckReport| matches!(c.status, Status::Checked | Status::Partial);
        self.checks.iter().any(|c| c.status == Status::Error)
            || !self.checks.iter().any(|c| ran(&c))
    }
}

/// When a rule calls something a problem. Fixed defaults; tests lower them.
#[derive(Debug, Clone)]
pub struct Thresholds {
    /// An inactive, uncapped slot keeping this much WAL is high, not medium.
    pub slot_retained_high_bytes: i64,
    /// XID or multixact age, as a share of the 2^31 limit, that's critical.
    pub wraparound_critical_pct: f64,
    /// Age past autovacuum_freeze_max_age × this: autovacuum isn't keeping
    /// up.
    pub freeze_overdue_factor: f64,
    pub xmin_medium_age: i64,
    pub xmin_high_age: i64,
    pub prepared_medium: Duration,
    pub prepared_high: Duration,
    pub sequence_medium_pct: f64,
    pub sequence_high_pct: f64,
    pub sequence_critical_pct: f64,
    /// A foreign key's referencing table smaller than this isn't reported.
    pub fk_min_bytes: i64,
    pub fk_medium_bytes: i64,
    /// A duplicate index this big is medium.
    pub index_large_bytes: i64,
    /// A table with fewer rows (or never analyzed) isn't judged on its
    /// autovacuum thresholds.
    pub autovacuum_min_rows: f64,
    /// Fewer checkpoints than this since the reset aren't judged.
    pub checkpoint_min: i64,
    pub checkpoint_low_pct: f64,
    pub checkpoint_medium_pct: f64,
    /// Temp bytes a day over the statistics' window.
    pub temp_low_per_day: i64,
    pub temp_medium_per_day: i64,
    /// With no window (statistics never reset), a total past this is low.
    pub temp_unknown_window_bytes: i64,
    /// work_mem × max_connections over (memory − shared_buffers).
    pub overcommit_low: f64,
    pub overcommit_medium: f64,
}

/// What the remote's config knows about the host that SQL can't see.
#[derive(Debug, Clone, Default)]
pub struct Host {
    pub memory_bytes: Option<i64>,
}

impl Default for Thresholds {
    fn default() -> Self {
        Thresholds {
            slot_retained_high_bytes: 1 << 30,
            wraparound_critical_pct: 50.0,
            freeze_overdue_factor: 1.5,
            xmin_medium_age: 10_000_000,
            xmin_high_age: 100_000_000,
            prepared_medium: Duration::from_secs(5 * 60),
            prepared_high: Duration::from_secs(60 * 60),
            sequence_medium_pct: 75.0,
            sequence_high_pct: 90.0,
            sequence_critical_pct: 98.0,
            fk_min_bytes: 1 << 20,
            fk_medium_bytes: 100 << 20,
            index_large_bytes: 1 << 30,
            autovacuum_min_rows: 1000.0,
            checkpoint_min: 10,
            checkpoint_low_pct: 20.0,
            checkpoint_medium_pct: 50.0,
            temp_low_per_day: 1 << 30,
            temp_medium_per_day: 100 << 30,
            temp_unknown_window_bytes: 10 << 30,
            overcommit_low: 1.0,
            overcommit_medium: 4.0,
        }
    }
}

/// The checks, in the order they run and report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Settings,
    SettingsNotInEffect,
    Slots,
    Archiver,
    Wraparound,
    XminHorizon,
    PreparedXacts,
    InvalidIndexes,
    AutovacuumTables,
    AutovacuumThresholds,
    Sequences,
    ForeignKeys,
    IndexOverlap,
    PrivilegedLogins,
    DefinerFunctions,
    PublicCreate,
    PublicGrants,
    Checkpoints,
    TempFiles,
    WorkMem,
}

impl Check {
    pub const ALL: &[Check] = &[
        Check::Settings,
        Check::SettingsNotInEffect,
        Check::Slots,
        Check::Archiver,
        Check::Wraparound,
        Check::XminHorizon,
        Check::PreparedXacts,
        Check::InvalidIndexes,
        Check::AutovacuumTables,
        Check::AutovacuumThresholds,
        Check::Sequences,
        Check::ForeignKeys,
        Check::IndexOverlap,
        Check::PrivilegedLogins,
        Check::DefinerFunctions,
        Check::PublicCreate,
        Check::PublicGrants,
        Check::Checkpoints,
        Check::TempFiles,
        Check::WorkMem,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Check::Settings => "settings",
            Check::SettingsNotInEffect => "settings_not_in_effect",
            Check::Slots => "replication_slots",
            Check::Archiver => "wal_archiver",
            Check::Wraparound => "wraparound",
            Check::XminHorizon => "xmin_horizon",
            Check::PreparedXacts => "prepared_xacts",
            Check::InvalidIndexes => "invalid_indexes",
            Check::AutovacuumTables => "autovacuum_tables",
            Check::Sequences => "sequences",
            Check::AutovacuumThresholds => "autovacuum_thresholds",
            Check::ForeignKeys => "foreign_keys",
            Check::IndexOverlap => "index_overlap",
            Check::PrivilegedLogins => "privileged_logins",
            Check::DefinerFunctions => "definer_functions",
            Check::PublicCreate => "public_create",
            Check::PublicGrants => "public_grants",
            Check::Checkpoints => "checkpoints",
            Check::TempFiles => "temp_files",
            Check::WorkMem => "work_mem",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Check::Settings => "Durability and autovacuum settings",
            Check::SettingsNotInEffect => "Configuration not in effect",
            Check::Slots => "Replication slots",
            Check::Archiver => "WAL archiving",
            Check::Wraparound => "Transaction ID wraparound",
            Check::XminHorizon => "Xmin horizon holders",
            Check::PreparedXacts => "Prepared transactions",
            Check::InvalidIndexes => "Invalid indexes (this database)",
            Check::AutovacuumTables => "Tables without autovacuum (this database)",
            Check::Sequences => "Sequences near their limit (this database)",
            Check::AutovacuumThresholds => "Autovacuum thresholds per table (this database)",
            Check::ForeignKeys => "Foreign keys without an index (this database)",
            Check::IndexOverlap => "Duplicate and redundant indexes (this database)",
            Check::PrivilegedLogins => "Superuser and BYPASSRLS logins",
            Check::DefinerFunctions => "SECURITY DEFINER functions (this database)",
            Check::PublicCreate => "Schemas anyone can create in (this database)",
            Check::PublicGrants => "Grants to PUBLIC (this database)",
            Check::Checkpoints => "Checkpoint pressure",
            Check::TempFiles => "Temp file churn",
            Check::WorkMem => "work_mem against the host's memory",
        }
    }
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod report_tests;
