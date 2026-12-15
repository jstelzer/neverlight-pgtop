//! Per-second rates for panes whose queries return cumulative counters
//! (#31): `r` flips the focused pane between the totals and their rates
//! between the last two snapshots (`neverlight_pgtop_core::rates`). Which columns are
//! counters, and which identify a row, is declared here per query.

use crate::query_system::{PredefinedQuery, QueryResult};
use neverlight_pgtop_core::rates::{Sample, per_second};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

/// A query's row key and counter columns, by field name.
pub struct RateSpec {
    pub key: &'static [&'static str],
    pub counters: &'static [&'static str],
}

pub fn spec(query: PredefinedQuery) -> Option<RateSpec> {
    use PredefinedQuery::*;
    let (key, counters): (&[&str], &[&str]) = match query {
        HighIOTables => (
            &["table"],
            &[
                "seq_scan",
                "idx_scan",
                "n_tup_ins",
                "n_tup_upd",
                "n_tup_del",
            ],
        ),
        IoStats => (
            &["backend_type", "object", "context"],
            &[
                "reads",
                "read_ms",
                "writes",
                "write_ms",
                "extends",
                "hits",
                "evictions",
                "fsyncs",
            ],
        ),
        DatabaseCounters => (
            &["database"],
            &[
                "checksum_failures",
                "deadlocks",
                "conflicts",
                "sessions_killed",
                "sessions_fatal",
                "temp_files",
            ],
        ),
        CheckpointStats => (
            &[],
            &[
                "timed",
                "requested",
                "write_ms",
                "sync_ms",
                "buffers_written",
                "restartpoints",
            ],
        ),
        DatabaseSizes => (&["datname"], &["size_bytes"]),
        TempFileUsage => (&["datname"], &["temp_files", "temp_bytes"]),
        _ => return None,
    };
    Some(RateSpec { key, counters })
}

/// A rate for a table cell or the top bar: more decimals the smaller it is.
pub fn format_rate(rate: f64) -> String {
    match rate {
        r if r < 1.0 => format!("{r:.3}"),
        r if r < 10.0 => format!("{r:.2}"),
        r if r < 1000.0 => format!("{r:.1}"),
        r => format!("{r:.0}"),
    }
}

/// Bytes per second, in the largest unit under 1024 of it.
pub fn format_bytes_rate(rate: f64) -> String {
    let mut value = rate;
    for unit in ["B", "kB", "MB", "GB"] {
        if value < 1024.0 {
            return format!("{} {unit}/s", format_rate(value));
        }
        value /= 1024.0;
    }
    format!("{} TB/s", format_rate(value))
}

fn column(result: &QueryResult, name: &str) -> Option<usize> {
    result.field_metadata.iter().position(|f| f.name == name)
}

fn row_key(result: &QueryResult, spec: &RateSpec, row: &[String]) -> String {
    let cells = spec.key.iter().filter_map(|k| column(result, k));
    cells
        .map(|i| row[i].as_str())
        .collect::<Vec<_>>()
        .join("\u{1f}")
}

/// The counters of `result` as a sample. A cell that isn't a number (an
/// error row) leaves its row out.
pub fn sample(spec: &RateSpec, result: &QueryResult, taken_at: Instant) -> Sample {
    let columns: Vec<_> = spec
        .counters
        .iter()
        .filter_map(|c| column(result, c))
        .collect();
    let rows = result
        .rows
        .iter()
        .filter_map(|row| {
            let values: Option<Vec<f64>> = columns.iter().map(|&i| row[i].parse().ok()).collect();
            Some((row_key(result, spec, row), values?))
        })
        .collect();
    Sample { taken_at, rows }
}

/// `result` with each counter replaced by its rate since `earlier`, `-`
/// where there's none yet, named as per second.
pub fn view(
    spec: &RateSpec,
    result: &QueryResult,
    earlier: Option<&Sample>,
    now: &Sample,
) -> QueryResult {
    let rates = earlier.map(|e| per_second(e, now)).unwrap_or_default();
    let columns: Vec<_> = spec
        .counters
        .iter()
        .filter_map(|c| column(result, c))
        .collect();
    let mut view = result.clone();
    view.query_name = format!("{} per s", result.query_name);
    for row in &mut view.rows {
        let key = row_key(result, spec, row);
        let row_rates = rates.get(&key);
        for (n, &i) in columns.iter().enumerate() {
            let rate = row_rates.and_then(|r| r.get(n).copied().flatten());
            row[i] = rate.map_or_else(|| "-".to_string(), format_rate);
        }
    }
    view
}

/// Each counting query's last sample and its rate view, and which queries
/// are shown as rates.
#[derive(Default)]
pub struct RateState {
    samples: HashMap<PredefinedQuery, Sample>,
    pub views: HashMap<PredefinedQuery, QueryResult>,
    shown: HashSet<PredefinedQuery>,
}

impl RateState {
    /// A new answer for `query`, its snapshot taken at `taken_at`.
    pub fn answered(&mut self, query: PredefinedQuery, result: &QueryResult, taken_at: Instant) {
        let Some(spec) = spec(query) else {
            return;
        };
        if result.error.is_some() {
            return;
        }
        let now = sample(&spec, result, taken_at);
        let view = view(&spec, result, self.samples.get(&query), &now);
        self.views.insert(query, view);
        self.samples.insert(query, now);
    }

    /// The rate view of `query`, if it's shown as rates.
    pub fn shown(&self, query: PredefinedQuery) -> Option<&QueryResult> {
        self.views
            .get(&query)
            .filter(|_| self.shown.contains(&query))
    }

    /// Flip `query` between totals and rates: what it shows now, or why
    /// it can't.
    pub fn toggle(&mut self, query: PredefinedQuery) -> String {
        if spec(query).is_none() {
            return format!("{} has no counters to rate", query.name());
        }
        if self.shown.remove(&query) {
            format!("{}: totals", query.name())
        } else {
            self.shown.insert(query);
            format!(
                "{}: per second, between the last two refreshes",
                query.name()
            )
        }
    }
}

#[cfg(test)]
#[path = "rates_tests.rs"]
pub(crate) mod tests;
