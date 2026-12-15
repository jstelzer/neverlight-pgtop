//! Phase 4's rules (#80) against canned rows: advice, every one, with the
//! window and settings it was judged in.

use super::*;
use crate::hunt::{Finding, Kind, Severity, Thresholds};
use neverlight_pgtop_queries::queries::hunt::{HuntCheckpoints, HuntMemory, HuntTempFiles};

fn t() -> Thresholds {
    Thresholds::default()
}

fn judged(found: &[Finding]) -> Vec<(&'static str, Severity, Kind)> {
    found.iter().map(|f| (f.rule, f.severity, f.kind)).collect()
}

fn evidence<'a>(f: &'a Finding, name: &str) -> &'a str {
    f.evidence
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.value.as_str())
        .unwrap_or_else(|| panic!("no {name} in {f:#?}"))
}

fn checkpoints(timed: i64, requested: i64) -> HuntCheckpoints {
    HuntCheckpoints {
        timed,
        requested,
        since: "2026-12-01 00:00:00+00".into(),
        max_wal_size: "1GB".into(),
        checkpoint_timeout: "5min".into(),
    }
}

#[test]
fn checkpoints_forced_before_their_time_by_share_once_there_are_enough() {
    let rule = "performance.checkpoint_pressure";
    assert!(
        checkpoint_pressure(&checkpoints(0, 9), &t()).is_empty(),
        "too few"
    );
    assert!(checkpoint_pressure(&checkpoints(81, 19), &t()).is_empty());
    assert_eq!(
        judged(&checkpoint_pressure(&checkpoints(80, 20), &t())),
        [(rule, Severity::Low, Kind::Advice)]
    );
    let found = checkpoint_pressure(&checkpoints(5, 5), &t());
    assert_eq!(judged(&found), [(rule, Severity::Medium, Kind::Advice)]);
    assert_eq!(evidence(&found[0], "requested_pct"), "50");
    assert_eq!(evidence(&found[0], "max_wal_size"), "1GB");
    assert_eq!(evidence(&found[0], "since"), "2026-12-01 00:00:00+00");
}

fn temp(bytes: i64, window: Option<f64>) -> HuntTempFiles {
    HuntTempFiles {
        database_name: "app".into(),
        temp_files: 12,
        temp_bytes: bytes,
        window_known: window.is_some(),
        window_seconds: window.unwrap_or(0.0),
        since: if window.is_some() {
            "2026-12-14 00:00:00+00".into()
        } else {
            String::new()
        },
        work_mem: "4MB".into(),
        log_temp_files: "-1".into(),
    }
}

#[test]
fn temp_files_by_their_daily_rate_and_never_a_rate_without_a_window() {
    let rule = "performance.temp_file_churn";
    let (gib, day) = (1i64 << 30, 86_400.0);
    assert!(temp_file_churn(&[temp(gib - 1, Some(day))], &t()).is_empty());
    let found = temp_file_churn(&[temp(2 * gib, Some(2.0 * day))], &t());
    assert_eq!(judged(&found), [(rule, Severity::Low, Kind::Advice)]);
    assert_eq!(evidence(&found[0], "per_day"), "1.0 GiB");
    assert_eq!(evidence(&found[0], "window"), "2d 0h");
    assert_eq!(evidence(&found[0], "work_mem"), "4MB");
    assert_eq!(
        judged(&temp_file_churn(&[temp(100 * gib, Some(day))], &t())),
        [(rule, Severity::Medium, Kind::Advice)]
    );
    // No window: no rate, however much; only a large total, and as low.
    assert!(temp_file_churn(&[temp(10 * gib - 1, None)], &t()).is_empty());
    let found = temp_file_churn(&[temp(500 * gib, None)], &t());
    assert_eq!(judged(&found), [(rule, Severity::Low, Kind::Advice)]);
    assert!(evidence(&found[0], "since").starts_with("unknown"));
    assert!(found[0].evidence.iter().all(|e| e.name != "per_day"));
}

fn memory(work_mem_mb: i64, max_connections: i64) -> HuntMemory {
    HuntMemory {
        work_mem_bytes: work_mem_mb << 20,
        work_mem: format!("{work_mem_mb}MB"),
        hash_mem_multiplier: 2.0,
        max_connections,
        shared_buffers_bytes: 4 << 30,
        shared_buffers: "4GB".into(),
    }
}

#[test]
fn work_mem_for_every_connection_against_the_memory_left() {
    let rule = "configuration.work_mem_overcommit";
    let host = 16i64 << 30; // 12 GiB left after shared_buffers
    assert!(
        work_mem_overcommit(&memory(64, 192), host, &t()).is_empty(),
        "exactly 12 GiB"
    );
    let found = work_mem_overcommit(&memory(64, 200), host, &t());
    assert_eq!(judged(&found), [(rule, Severity::Low, Kind::Advice)]);
    assert_eq!(evidence(&found[0], "all_at_once"), "12.5 GiB");
    assert_eq!(evidence(&found[0], "host_memory"), "16.0 GiB");
    assert_eq!(
        judged(&work_mem_overcommit(&memory(256, 500), host, &t())),
        [(rule, Severity::Medium, Kind::Advice)]
    );
    // shared_buffers past the host's memory: nothing left, any work_mem is too much.
    assert_eq!(
        judged(&work_mem_overcommit(&memory(1, 1), 2 << 30, &t())),
        [(rule, Severity::Medium, Kind::Advice)]
    );
}
