//! Running a hunt: each check's query through the pool, one at a time,
//! under the same session limits as monitoring, its rows judged by its
//! rule (`rules/`). A check whose query fails reports Error and the hunt
//! goes on.

use super::{Check, CheckReport, Finding, Host, Report, SCHEMA, Status, Thresholds, rules};
use crate::db::{DbClient, describe};
use crate::sessions::Sessions;
use neverlight_pgtop_queries::queries::hunt::{
    hunt_archiver, hunt_autovacuum_off, hunt_autovacuum_thresholds, hunt_checkpoints, hunt_context,
    hunt_definer_functions, hunt_fk_unindexed, hunt_index_overlap, hunt_memory, hunt_prepared,
    hunt_privileged_logins, hunt_public_create, hunt_public_grants, hunt_settings, hunt_slots,
    hunt_temp_files, hunt_unreadable_sequences, hunt_wraparound,
};
use neverlight_pgtop_queries::queries::top_bar_query::sessions_visible;
use std::error::Error;

/// What the server is, for checks that depend on it.
struct Server {
    aurora: bool,
    sessions: Sessions,
    memory: Option<i64>,
}

type Outcome = (Status, Vec<String>, Vec<Finding>);

fn checked(found: Vec<Finding>) -> Outcome {
    (Status::Checked, Vec::new(), found)
}

impl DbClient {
    /// Run every check, one at a time: the report, or why the hunt couldn't
    /// start (the server unreachable, the session refused).
    pub async fn hunt(&self, t: &Thresholds, host: &Host) -> Result<Report, Box<dyn Error>> {
        let session = self.session().await?;
        let context = hunt_context().bind(&session).one().await?;
        let aurora = self.is_aurora(&session).await?;
        let sessions =
            Sessions::from_read_all_stats(sessions_visible().bind(&session).one().await?);
        drop(session);
        let server = Server {
            aurora,
            sessions,
            memory: host.memory_bytes,
        };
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
                let row = hunt_settings().bind(&session).one().await?;
                let found = rules::settings(&row);
                if server.aurora {
                    (
                        Status::Checked,
                        vec!["full_page_writes: Aurora's storage doesn't tear pages".to_string()],
                        found,
                    )
                } else {
                    checked([found, rules::full_page_writes(&row)].concat())
                }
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
            Check::PrivilegedLogins => {
                let session = self.session().await?;
                checked(rules::privileged_logins(
                    &hunt_privileged_logins().bind(&session).all().await?,
                ))
            }
            Check::DefinerFunctions => {
                let session = self.session().await?;
                checked(rules::definer_search_path(
                    &hunt_definer_functions().bind(&session).all().await?,
                ))
            }
            Check::PublicCreate => {
                let session = self.session().await?;
                checked(rules::public_create(
                    &hunt_public_create().bind(&session).all().await?,
                ))
            }
            Check::PublicGrants => {
                let session = self.session().await?;
                checked(rules::public_grants(
                    &hunt_public_grants().bind(&session).all().await?,
                ))
            }
            Check::Checkpoints if server.aurora => (
                Status::NotApplicable,
                vec!["Aurora's storage does the checkpointing".to_string()],
                Vec::new(),
            ),
            Check::Checkpoints => {
                let session = self.session().await?;
                checked(rules::checkpoint_pressure(
                    &hunt_checkpoints().bind(&session).one().await?,
                    t,
                ))
            }
            Check::TempFiles => {
                let session = self.session().await?;
                checked(rules::temp_file_churn(
                    &hunt_temp_files().bind(&session).all().await?,
                    t,
                ))
            }
            Check::WorkMem => match server.memory {
                None => (
                    Status::NotChecked,
                    vec![
                        "the host's memory isn't visible from SQL: set the remote's memory \
                         (remote add --memory 16GiB, or \"memory\" in config.json)"
                            .to_string(),
                    ],
                    Vec::new(),
                ),
                Some(memory) => {
                    let session = self.session().await?;
                    checked(rules::work_mem_overcommit(
                        &hunt_memory().bind(&session).one().await?,
                        memory,
                        t,
                    ))
                }
            },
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
