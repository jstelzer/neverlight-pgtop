use super::*;
use crate::app::App;
use crate::render_tests::{app_with, remote};
use neverlight_pgtop_core::top_bar::TopBarSample;
use std::time::Duration;

#[test]
fn every_rate_spec_names_its_querys_columns() {
    for query in PredefinedQuery::ALL {
        let Some(spec) = spec(*query) else { continue };
        let fields: Vec<_> = crate::catalog::field_metadata(*query)
            .iter()
            .map(|f| f.name)
            .collect();
        for name in spec.key.iter().chain(spec.counters) {
            assert!(fields.contains(name), "{}: no column {name}", query.name());
        }
        for counter in spec.counters {
            let field = crate::catalog::field_metadata(*query)
                .iter()
                .find(|f| f.name == *counter)
                .expect("checked above");
            assert_eq!(
                field.rust_type,
                "i64",
                "{}.{counter}: a counter",
                query.name()
            );
        }
    }
}

/// High IO Tables with rows of (table, seq_scan, idx_scan, ins, upd, del).
fn high_io(rows: &[(&str, [i64; 5])]) -> QueryResult {
    let fields = crate::catalog::field_metadata(PredefinedQuery::HighIOTables);
    let rows = rows
        .iter()
        .map(|(t, c)| {
            let mut row = vec![t.to_string()];
            row.extend(c.iter().map(|v| v.to_string()));
            row
        })
        .collect();
    QueryResult::success(rows, "High IO Tables".to_string(), fields.to_vec())
}

#[test]
fn a_rate_view_shows_each_counter_per_second_by_row() {
    let mut state = RateState::default();
    let q = PredefinedQuery::HighIOTables;
    let t0 = Instant::now();
    state.answered(q, &high_io(&[("a", [10, 0, 0, 0, 0])]), t0);
    let first = &state.views[&q];
    assert_eq!(first.rows[0][1..], ["-"; 5], "one sample: no rates yet");
    assert_eq!(first.query_name, "High IO Tables per s");

    let later = t0 + Duration::from_secs(5);
    let result = high_io(&[("b", [1, 1, 1, 1, 1]), ("a", [60, 5, 0, 2, 0])]);
    state.answered(q, &result, later);
    let view = &state.views[&q];
    assert_eq!(view.rows[0], ["b", "-", "-", "-", "-", "-"], "a new row");
    assert_eq!(
        view.rows[1],
        ["a", "10.0", "1.00", "0.000", "0.400", "0.000"]
    );
    assert_eq!(result.rows[1][1], "60", "the totals are untouched");

    let reset = t0 + Duration::from_secs(10);
    state.answered(q, &high_io(&[("a", [3, 5, 0, 2, 0])]), reset);
    assert_eq!(
        state.views[&q].rows[0][1..3],
        ["-", "0.000"],
        "seq_scan reset"
    );
}

#[test]
fn r_flips_the_focused_pane_between_totals_and_rates() {
    let mut app = app_with(&remote(), "default");
    app.tabs.index = 2; // Stats: High IO Tables on top
    let q = PredefinedQuery::HighIOTables;
    let totals = high_io(&[("a", [10, 0, 0, 0, 0])]);
    app.rates.answered(q, &totals, Instant::now());
    app.query_results.insert(q, totals);
    let name = |app: &App| app.get_focused_pane_result().unwrap().query_name.clone();
    assert_eq!(name(&app), "High IO Tables");
    app.on_key_code(crossterm::event::KeyCode::Char('r'));
    assert_eq!(name(&app), "High IO Tables per s");
    assert!(
        app.notice
            .as_deref()
            .is_some_and(|n| n.contains("per second"))
    );
    app.on_key_code(crossterm::event::KeyCode::Char('r'));
    assert_eq!(name(&app), "High IO Tables");

    app.tabs.index = 0; // Main: Active Connections has no counters
    app.on_key_code(crossterm::event::KeyCode::Char('r'));
    assert!(
        app.notice
            .as_deref()
            .is_some_and(|n| n.contains("no counters"))
    );
}

#[test]
fn rates_read_well() {
    assert_eq!(format_rate(0.25), "0.250");
    assert_eq!(format_rate(4.567), "4.57");
    assert_eq!(format_rate(512.04), "512.0");
    assert_eq!(format_rate(123456.7), "123457");
    assert_eq!(format_bytes_rate(900.0), "900.0 B/s");
    assert_eq!(format_bytes_rate(3.0 * 1024.0 * 1024.0), "3.00 MB/s");
}

pub(crate) fn top_bar(epoch: i64, xacts: i64, tuples: i64, wal: i64) -> TopBarSample {
    let info = neverlight_pgtop_core::db::TopBarInfo {
        pg_version: "PostgreSQL 18.1".to_string(),
        cache_hit_ratio: 99.into(),
        active_connections: 3,
        db_size_mb: 10.into(),
        total_sessions: 0,
        total_deadlocks: 0,
        total_transactions: xacts,
        total_tuples_returned: tuples,
        stats_reset_epoch: 0.into(),
        current_epoch: epoch.into(),
        replication_lag_seconds: None,
        ssl: true,
    };
    TopBarSample {
        info,
        wal_bytes: Some(wal),
        aurora: false,
        sessions: neverlight_pgtop_core::sessions::Sessions::All,
    }
}

#[test]
fn without_a_wal_counter_there_is_no_wal_rate_and_the_rest_still_is() {
    let mut info = crate::state::ConnectionInfo::default();
    let aurora = |epoch, xacts| TopBarSample {
        wal_bytes: None,
        aurora: true,
        ..top_bar(epoch, xacts, 0, 0)
    };
    crate::jobs::apply_top_bar(&mut info, &aurora(1000, 100));
    crate::jobs::apply_top_bar(&mut info, &aurora(1010, 200));
    assert_eq!(info.tps, Some(10.0));
    assert_eq!(info.wal_per_s, None);
}

#[test]
fn the_top_bars_rates_are_between_its_last_two_samples() {
    let mut info = crate::state::ConnectionInfo::default();
    crate::jobs::apply_top_bar(&mut info, &top_bar(1000, 5000, 90000, 1 << 20));
    assert_eq!((info.tps, info.qps, info.wal_per_s), (None, None, None));
    crate::jobs::apply_top_bar(&mut info, &top_bar(1010, 5100, 91000, 3 << 20));
    assert_eq!(info.tps, Some(10.0));
    assert_eq!(info.qps, Some(100.0));
    assert_eq!(info.wal_per_s, Some(f64::from(2 << 20) / 10.0));
    // pg_stat_reset: the counters start over, and there's no rate for it.
    crate::jobs::apply_top_bar(&mut info, &top_bar(1025, 30, 91300, 4 << 20));
    assert_eq!(info.tps, None);
    assert_eq!(info.qps, Some(20.0));
}

#[test]
fn an_error_between_two_answers_keeps_the_earlier_sample() {
    let mut state = RateState::default();
    let q = PredefinedQuery::HighIOTables;
    let t0 = Instant::now();
    state.answered(q, &high_io(&[("a", [10, 0, 0, 0, 0])]), t0);
    let failed = QueryResult::error("timeout".to_string(), "High IO Tables".to_string());
    state.answered(q, &failed, t0 + Duration::from_secs(5));
    state.answered(
        q,
        &high_io(&[("a", [30, 0, 0, 0, 0])]),
        t0 + Duration::from_secs(10),
    );
    assert_eq!(
        state.views[&q].rows[0][1], "2.00",
        "over the 10 s since the last good one"
    );
}
