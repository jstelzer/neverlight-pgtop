//! The link keeps `specs/Reconnect.tla`'s invariants: the backoff never
//! shrinks while down, nothing connects before it runs out, and success
//! starts it over.

use super::*;

const JITTERS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 0.999];

#[test]
fn the_wait_doubles_to_the_cap_and_never_shrinks_whatever_the_jitter() {
    assert_eq!(MAX_LEVEL, 6, "1, 2, 4, 8, 16, then 30 s");
    for level in 1..MAX_LEVEL {
        let longest_here = JITTERS.iter().map(|&j| wait(level, j)).max().unwrap();
        let shortest_next = JITTERS.iter().map(|&j| wait(level + 1, j)).min().unwrap();
        assert!(
            shortest_next >= longest_here,
            "level {level}: up to {longest_here:?}, then as little as {shortest_next:?}"
        );
    }
    for &j in &JITTERS {
        assert!(wait(MAX_LEVEL + 3, j) <= CAP);
        assert!(wait(MAX_LEVEL + 3, j) >= wait(MAX_LEVEL - 1, 0.999));
        assert!(wait(1, j) >= BASE / 2);
    }
}

#[test]
fn down_refuses_until_the_backoff_runs_out_then_lets_one_through() {
    let t0 = Instant::now();
    let mut link = Link::default();
    assert_eq!(link.may_connect(t0), Ok(()));
    link.failed(t0, "connection refused".into(), 0.0);
    let first = wait(1, 0.0);
    assert!(link.may_connect(t0).is_err());
    assert!(
        link.may_connect(t0 + first - Duration::from_millis(1))
            .is_err()
    );
    assert_eq!(link.may_connect(t0 + first), Ok(()));
    let Err(Refused(status)) = link.may_connect(t0) else {
        panic!("refused");
    };
    assert_eq!(
        status.to_string(),
        "reconnecting (attempt 1, next in 1s): connection refused"
    );
}

#[test]
fn each_failure_raises_the_level_to_its_cap_and_success_starts_over() {
    let mut now = Instant::now();
    let mut link = Link::default();
    let mut last = 0;
    for _ in 0..MAX_LEVEL + 3 {
        link.failed(now, "down".into(), 0.5);
        assert!(
            link.level() >= last,
            "shrank from {last} to {}",
            link.level()
        );
        last = link.level();
        now += CAP;
    }
    assert_eq!(link.level(), MAX_LEVEL);
    link.succeeded();
    assert_eq!(link.level(), 0);
    assert_eq!(link.status(now), Status::Connected);
    link.failed(now, "down".into(), 0.5);
    assert_eq!(link.level(), 1, "a new outage starts at the first wait");
}

#[test]
fn jitter_is_in_range_and_varies() {
    let samples: Vec<f64> = (0..64).map(|_| jitter()).collect();
    assert!(
        samples.iter().all(|j| (0.0..1.0).contains(j)),
        "{samples:?}"
    );
    let first = samples[0];
    assert!(samples.iter().any(|&j| j != first), "{samples:?}");
}
