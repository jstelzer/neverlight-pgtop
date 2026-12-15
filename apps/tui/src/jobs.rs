//! What the TUI asks the scheduler (`neverlight_pgtop_core::runner`) for: who shows
//! what (consumers), what can run (jobs), and how a run's result comes back.
//! The TUI starts no query itself.

use crate::query_system::{PredefinedQuery, QueryRegistry, QueryResult};
use crate::state::ConnectionInfo;
use neverlight_pgtop_core::rates::rate;
use neverlight_pgtop_core::runner::Exec;
use neverlight_pgtop_core::top_bar::TopBarSample;
use rust_decimal::prelude::*;
use std::sync::Arc;

/// Who shows results: a pane of the current tab, the Queries tab's pick
/// from the modal, the top bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Consumer {
    /// A pane of the current tab, by index.
    Pane(usize),
    Modal,
    TopBar,
}

/// What the scheduler runs: a catalog query, or the top bar's stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Job {
    Query(PredefinedQuery),
    TopBar,
}

/// A run's result. Errors are inside: a run always finishes.
pub enum JobResult {
    Table(QueryResult),
    TopBar(Result<TopBarSample, String>),
}

/// How the scheduler runs each job: through the catalog's executors, or
/// the top bar's query.
pub fn exec(registry: &QueryRegistry) -> Exec<Job, JobResult> {
    let executors = registry.executors();
    Arc::new(move |job, db| match job {
        Job::Query(query) => {
            let executor = executors.get(&query).cloned();
            Box::pin(async move {
                let Some(executor) = executor else {
                    return JobResult::Table(QueryResult::error(
                        "no executor registered".to_string(),
                        query.name().to_string(),
                    ));
                };
                JobResult::Table(match executor(db).await {
                    Ok(result) => result,
                    Err(e) => QueryResult::error(e.to_string(), query.name().to_string()),
                })
            })
        }
        Job::TopBar => Box::pin(async move {
            JobResult::TopBar(db.top_bar_sample().await.map_err(|e| {
                neverlight_pgtop_core::credentials::credential_problem(e.as_ref())
                    .unwrap_or_else(|| neverlight_pgtop_core::db::describe(e.as_ref()))
            }))
        }),
    })
}

/// A top bar sample, or why there wasn't one: shown until a sample works.
pub fn apply_top_bar_sample(info: &mut ConnectionInfo, sample: &Result<TopBarSample, String>) {
    match sample {
        Ok(sample) => {
            info.problem = None;
            apply_top_bar(info, sample);
        }
        Err(problem) => info.problem = Some(problem.clone()),
    }
}

/// The top bar's figures from a sample.
pub fn apply_top_bar(info: &mut ConnectionInfo, sample: &TopBarSample) {
    let stats = &sample.info;
    if let Some(version) = stats.pg_version.split_whitespace().nth(1) {
        info.version = Some(version.to_string());
    }
    info.cache_hit_ratio = stats.cache_hit_ratio.to_f64();
    info.db_size_mb = stats.db_size_mb.to_f64();
    info.total_connections = Some(stats.active_connections);
    info.replication_lag_seconds = stats.replication_lag_seconds;
    info.transport = Some(crate::state::Transport::from_ssl(stats.ssl));
    info.sessions = sample.sessions;
    // Rates between this sample and the last, timed by the server's clock
    // (#31): none from the first sample, and none for a counter that went
    // down (stats reset).
    let Some(now) = stats.current_epoch.to_f64() else {
        return;
    };
    // No WAL counter on Aurora: no WAL rate.
    let counters = [
        Some(stats.total_transactions as f64),
        Some(stats.total_tuples_returned as f64),
        sample.wal_bytes.map(|bytes| bytes as f64),
    ];
    if let Some((then, before)) = info.last_sample {
        let rate = |i: usize| match (before[i], counters[i]) {
            (Some(before), Some(now_value)) => rate(before, now_value, now - then),
            _ => None,
        };
        (info.tps, info.qps, info.wal_per_s) = (rate(0), rate(1), rate(2));
    }
    info.last_sample = Some((now, counters));
}
