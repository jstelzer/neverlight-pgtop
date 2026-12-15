//! Hunter mode (#80): instead of showing what the server is doing, look for
//! what will cause its next incident. Each check runs one query through the
//! pool, under the same session limits as monitoring, one at a time; its
//! rule (`rules.rs`, pure) turns the rows into findings. Every finding
//! carries its evidence, the risk and a remediation, as text: pgtop never
//! applies one, and its sessions are read-only anyway.
//!
//! A check that needs a privilege the role lacks says so (`not_checked`,
//! or `partial` when only some objects were out of reach), never passes
//! silently. Thresholds are fixed defaults (`Thresholds::default`); tests
//! lower them to exercise a rule without waiting an hour.

pub mod rules;

use crate::db::{DbClient, describe};
use crate::sessions::Sessions;
use pgtop_queries::queries::hunt::{
    hunt_archiver, hunt_autovacuum_off, hunt_autovacuum_thresholds, hunt_context,
    hunt_fk_unindexed, hunt_index_overlap, hunt_prepared, hunt_settings, hunt_slots,
    hunt_unreadable_sequences, hunt_wraparound,
};
use pgtop_queries::queries::top_bar_query::sessions_visible;
use serde::Serialize;
use std::error::Error;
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
        }
    }
}

/// What the server is, for checks that depend on it.
struct Server {
    aurora: bool,
    sessions: Sessions,
}

type Outcome = (Status, Vec<String>, Vec<Finding>);

fn checked(found: Vec<Finding>) -> Outcome {
    (Status::Checked, Vec::new(), found)
}

impl DbClient {
    /// Run every check, one at a time: the report, or why the hunt couldn't
    /// start (the server unreachable, the session refused).
    pub async fn hunt(&self, t: &Thresholds) -> Result<Report, Box<dyn Error>> {
        let session = self.session().await?;
        let context = hunt_context().bind(&session).one().await?;
        let aurora = self.is_aurora(&session).await?;
        let sessions =
            Sessions::from_read_all_stats(sessions_visible().bind(&session).one().await?);
        drop(session);
        let server = Server { aurora, sessions };
        let mut checks = Vec::new();
        let mut findings = Vec::new();
        for &check in Check::ALL {
            let (status, notes, found) = match self.check(check, t, &server).await {
                Ok(outcome) => outcome,
                Err(e) => (Status::Error, vec![describe(e.as_ref())], Vec::new()),
            };
            checks.push(CheckReport {
                id: check.id(),
                title: check.title(),
                status,
                notes,
            });
            findings.extend(found);
        }
        findings
            .sort_by(|a, b| (b.severity, a.rule, &a.object).cmp(&(a.severity, b.rule, &b.object)));
        Ok(Report {
            schema: SCHEMA,
            server_version: context.server_version,
            database: context.database,
            in_recovery: context.in_recovery,
            aurora,
            checks,
            findings,
        })
    }

    async fn check(
        &self,
        check: Check,
        t: &Thresholds,
        server: &Server,
    ) -> Result<Outcome, Box<dyn Error>> {
        Ok(match check {
            Check::Settings => {
                let session = self.session().await?;
                checked(rules::settings(
                    &hunt_settings().bind(&session).one().await?,
                ))
            }
            Check::SettingsNotInEffect => {
                let (found, gaps) =
                    rules::settings_not_in_effect(&self.settings_not_in_effect().await?);
                let status = if gaps.is_empty() {
                    Status::Checked
                } else {
                    Status::Partial
                };
                (status, gaps, found)
            }
            Check::Slots => {
                let session = self.session().await?;
                checked(rules::slots(&hunt_slots().bind(&session).all().await?, t))
            }
            Check::Archiver if server.aurora => (
                Status::NotApplicable,
                vec!["Aurora's storage keeps the WAL; it isn't archived".to_string()],
                Vec::new(),
            ),
            Check::Archiver => {
                let session = self.session().await?;
                checked(rules::archiver(
                    &hunt_archiver().bind(&session).one().await?,
                ))
            }
            Check::Wraparound => {
                let session = self.session().await?;
                checked(rules::wraparound(
                    &hunt_wraparound().bind(&session).all().await?,
                    t,
                ))
            }
            Check::XminHorizon => {
                let found = rules::xmin(&self.xmin_horizon().await?, t);
                match server.sessions {
                    Sessions::All => checked(found),
                    Sessions::OwnOnly => (
                        Status::Partial,
                        vec![format!(
                            "other sessions' snapshots not checked: needs pg_read_all_stats ({})",
                            "GRANT pg_monitor"
                        )],
                        found,
                    ),
                }
            }
            Check::PreparedXacts => {
                let session = self.session().await?;
                checked(rules::prepared(
                    &hunt_prepared().bind(&session).all().await?,
                    t,
                ))
            }
            Check::InvalidIndexes => {
                checked(rules::invalid_indexes(&self.invalid_indexes().await?))
            }
            Check::AutovacuumTables => {
                let session = self.session().await?;
                checked(rules::autovacuum_tables(
                    &hunt_autovacuum_off().bind(&session).all().await?,
                ))
            }
            Check::AutovacuumThresholds => {
                let session = self.session().await?;
                checked(rules::autovacuum_thresholds(
                    &hunt_autovacuum_thresholds().bind(&session).all().await?,
                    t,
                ))
            }
            Check::ForeignKeys => {
                let session = self.session().await?;
                checked(rules::fk_unindexed(
                    &hunt_fk_unindexed().bind(&session).all().await?,
                    t,
                ))
            }
            Check::IndexOverlap => {
                let session = self.session().await?;
                checked(rules::index_overlap(
                    &hunt_index_overlap().bind(&session).all().await?,
                    t,
                ))
            }
            Check::Sequences => {
                let found = rules::sequences(&self.sequences_near_limit().await?, t);
                let session = self.session().await?;
                let unreadable = hunt_unreadable_sequences().bind(&session).one().await?;
                if unreadable == 0 {
                    checked(found)
                } else {
                    (
                        Status::Partial,
                        vec![format!(
                            "{unreadable} sequences not checked: needs SELECT or USAGE on them"
                        )],
                        found,
                    )
                }
            }
        })
    }
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod report_tests;
