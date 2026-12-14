//! Rates from successive snapshots (#31): a counter's change between two
//! samples over the time between them. Computed here from results the
//! scheduler delivered, not in SQL: a query reads its counters once, and
//! the scheduler only ever delivers a query's newer runs, so each pair is
//! in order.

use std::collections::BTreeMap;
use std::time::Instant;

/// One sample of a query's counters, by row key.
#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub taken_at: Instant,
    pub rows: BTreeMap<String, Vec<f64>>,
}

/// Each row's counters per second between `earlier` and `later`, by key.
/// A row new in `later`, or a counter that went down (stats reset, a table
/// dropped and recreated), has no rate for this interval: `None`, never a
/// negative or a made-up number. Nothing at all if no time passed.
pub fn per_second(earlier: &Sample, later: &Sample) -> BTreeMap<String, Vec<Option<f64>>> {
    let seconds = later
        .taken_at
        .saturating_duration_since(earlier.taken_at)
        .as_secs_f64();
    if seconds <= 0.0 {
        return BTreeMap::new();
    }
    later
        .rows
        .iter()
        .map(|(key, now)| {
            let before = earlier.rows.get(key);
            let rates = now
                .iter()
                .enumerate()
                .map(|(i, now)| {
                    let before = before?.get(i)?;
                    let delta = now - before;
                    (delta >= 0.0).then_some(delta / seconds)
                })
                .collect();
            (key.clone(), rates)
        })
        .collect()
}

/// The rate of one counter between two readings `seconds` apart, if it
/// didn't go down.
pub fn rate(before: f64, now: f64, seconds: f64) -> Option<f64> {
    (seconds > 0.0 && now >= before).then(|| (now - before) / seconds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn sample(at: Instant, rows: &[(&str, &[f64])]) -> Sample {
        Sample {
            taken_at: at,
            rows: rows
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_vec()))
                .collect(),
        }
    }

    #[test]
    fn a_rate_is_the_change_over_the_time_between() {
        let t0 = Instant::now();
        let earlier = sample(t0, &[("a", &[100.0, 7.0]), ("gone", &[1.0])]);
        let later = sample(
            t0 + Duration::from_secs(4),
            &[("a", &[140.0, 7.0]), ("new", &[9.0])],
        );
        let rates = per_second(&earlier, &later);
        assert_eq!(rates["a"], [Some(10.0), Some(0.0)]);
        assert_eq!(rates["new"], [None], "no earlier reading");
        assert!(!rates.contains_key("gone"), "only rows still there");
    }

    #[test]
    fn a_counter_that_went_down_has_no_rate() {
        let t0 = Instant::now();
        let earlier = sample(t0, &[("a", &[500.0, 1.0])]);
        let later = sample(t0 + Duration::from_secs(5), &[("a", &[20.0, 6.0])]);
        assert_eq!(per_second(&earlier, &later)["a"], [None, Some(1.0)]);
        assert_eq!(rate(500.0, 20.0, 5.0), None);
        assert_eq!(rate(20.0, 30.0, 5.0), Some(2.0));
    }

    #[test]
    fn no_time_no_rates() {
        let t0 = Instant::now();
        let s = sample(t0, &[("a", &[1.0])]);
        assert!(per_second(&s, &s).is_empty());
        let later = sample(t0 + Duration::from_secs(1), &[("a", &[2.0])]);
        assert!(per_second(&later, &s).is_empty(), "out of order: nothing");
        assert_eq!(rate(1.0, 2.0, 0.0), None);
    }
}
