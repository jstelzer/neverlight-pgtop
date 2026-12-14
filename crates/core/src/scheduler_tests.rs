use super::*;

const SEC: Duration = Duration::from_secs(1);

fn pacing() -> Pacing {
    Pacing {
        base: 5 * SEC,
        max: 60 * SEC,
        deadline: 10 * SEC,
    }
}

fn starts(step: &Step<u8>) -> Vec<(RunId, u8)> {
    step.commands
        .iter()
        .filter_map(|c| match c {
            Command::Start { run, query } => Some((*run, *query)),
            Command::Cancel { .. } => None,
        })
        .collect()
}

fn cancels(step: &Step<u8>) -> Vec<RunId> {
    step.commands
        .iter()
        .filter_map(|c| match c {
            Command::Cancel { run } => Some(*run),
            Command::Start { .. } => None,
        })
        .collect()
}

fn only_start(step: &Step<u8>) -> RunId {
    let started = starts(step);
    let [(run, _)] = started.as_slice() else {
        panic!("expected one start: {step:?}");
    };
    *run
}

#[test]
fn consumers_of_one_query_share_its_run() {
    let t = Instant::now();
    let mut s = Scheduler::new(4);
    let first = s.want(1, Some((7, pacing())), t);
    let second = s.want(2, Some((7, pacing())), t);
    assert_eq!(starts(&first).len(), 1);
    assert!(starts(&second).is_empty(), "{second:?}");
    s.check_invariants();
}

#[test]
fn a_refresh_due_while_running_waits_for_the_run() {
    let t = Instant::now();
    let mut s = Scheduler::new(4);
    let run = only_start(&s.want(1, Some((7, pacing())), t));
    // Intervals pass while the server is slow: nothing queues behind it.
    for n in 1..=9 {
        let step = s.tick(t + n * SEC);
        assert!(step.commands.is_empty(), "{step:?}");
        assert_eq!(s.queue_len(), 0);
    }
    // It answers at 9 s; the next run waits a full interval (9 s * 4 = 36 s).
    let done = s.finished(run, t + 9 * SEC);
    assert_eq!(done.deliveries.len(), 1);
    assert!(done.commands.is_empty(), "{done:?}");
    assert!(starts(&s.tick(t + 44 * SEC)).is_empty());
    assert_eq!(starts(&s.tick(t + 45 * SEC)).len(), 1);
    s.check_invariants();
}

#[test]
fn a_cancelled_run_holds_its_slot_until_the_server_confirms() {
    let t = Instant::now();
    let mut s = Scheduler::new(1);
    let run = only_start(&s.want(1, Some((7, pacing())), t));
    // The pane switches query: the old run is cancelled, the new one waits.
    let switched = s.want(1, Some((8, pacing())), t + SEC);
    assert_eq!(cancels(&switched), [run]);
    assert!(starts(&switched).is_empty(), "budget 1 is still taken");
    assert_eq!(s.in_flight_count(), 1);
    s.check_invariants();
    // Confirmed: its answer is discarded, and the slot goes to the new query.
    let confirmed = s.finished(run, t + 2 * SEC);
    assert!(confirmed.deliveries.is_empty(), "{confirmed:?}");
    assert_eq!(starts(&confirmed), [(RunId(2), 8)]);
    s.check_invariants();
}

#[test]
fn a_run_past_its_deadline_times_out_and_backs_off() {
    let t = Instant::now();
    let mut s = Scheduler::new(1);
    let run = only_start(&s.want(1, Some((7, pacing())), t));
    let late = s.tick(t + 10 * SEC);
    assert_eq!(cancels(&late), [run]);
    assert_eq!(
        late.deliveries
            .iter()
            .map(|d| d.outcome)
            .collect::<Vec<_>>(),
        [Outcome::TimedOut]
    );
    assert_eq!(s.interval(7), Some(60 * SEC));
    // Outcome unknown: the slot stays taken, even long after.
    s.want(2, Some((8, pacing())), t + 11 * SEC);
    assert!(starts(&s.tick(t + 100 * SEC)).is_empty());
    let confirmed = s.finished(run, t + 101 * SEC);
    assert!(
        confirmed.deliveries.is_empty(),
        "already reported timed out"
    );
    assert_eq!(starts(&confirmed), [(RunId(2), 8)]);
    s.check_invariants();
}

#[test]
fn a_slow_query_backs_off_alone_and_recovers() {
    let t = Instant::now();
    let mut s = Scheduler::new(4);
    let slow = only_start(&s.want(1, Some((7, pacing())), t));
    let fast = only_start(&s.want(2, Some((8, pacing())), t));
    s.finished(slow, t + 4 * SEC);
    s.finished(fast, t + SEC / 10);
    assert_eq!(s.interval(7), Some(16 * SEC), "4 s * COST_FACTOR");
    assert_eq!(
        s.interval(8),
        Some(5 * SEC),
        "the other query keeps its base"
    );
    // Fast again: back to base.
    let step = s.tick(t + 20 * SEC);
    let Some(&(again, _)) = starts(&step).iter().find(|(_, q)| *q == 7) else {
        panic!("7 didn't run again: {step:?}");
    };
    s.finished(again, t + 20 * SEC + SEC / 10);
    assert_eq!(s.interval(7), Some(5 * SEC));
}

#[test]
fn every_wanted_query_gets_its_turn_in_order() {
    // Budget 1, three queries, each run taking as long as the interval:
    // every query is due all the time, so only the queue's order decides
    // who runs. FIFO is a strict rotation; anything else starves one.
    let t = Instant::now();
    let mut s = Scheduler::new(1);
    let saturated = Pacing {
        base: SEC,
        max: SEC,
        deadline: 10 * SEC,
    };
    let mut order = Vec::new();
    let mut running = None;
    for q in [1, 2, 3] {
        for (run, query) in starts(&s.want(q, Some((q, saturated)), t)) {
            running = Some(run);
            order.push(query);
        }
    }
    for n in 1..=12u32 {
        let Some(run) = running.take() else {
            panic!("the budget went idle: {order:?}");
        };
        for (run, query) in starts(&s.finished(run, t + n * SEC)) {
            running = Some(run);
            order.push(query);
        }
        s.check_invariants();
    }
    let rotation: Vec<u8> = order.iter().take(3).copied().collect();
    for (i, q) in order.iter().enumerate() {
        assert_eq!(*q, rotation[i % 3], "not a rotation: {order:?}");
    }
}

#[test]
fn a_timeout_slows_only_its_own_query() {
    let t = Instant::now();
    let mut s = Scheduler::new(2);
    s.want(1, Some((7, pacing())), t);
    let other = only_start(&s.want(2, Some((8, pacing())), t));
    s.finished(other, t + SEC / 10);
    s.tick(t + 10 * SEC);
    assert_eq!(s.interval(7), Some(60 * SEC));
    assert_eq!(s.interval(8), Some(5 * SEC));
}

#[test]
fn a_query_nobody_wants_leaves_the_queue() {
    let t = Instant::now();
    let mut s = Scheduler::new(1);
    s.want(1, Some((7, pacing())), t);
    s.want(2, Some((8, pacing())), t);
    assert_eq!(s.queue_len(), 1);
    let gone = s.want(2, None, t + SEC);
    assert_eq!(s.queue_len(), 0);
    assert!(gone.commands.is_empty(), "nothing of 8's was running");
    s.check_invariants();
}

#[test]
fn a_result_goes_stale_after_three_intervals() {
    let t = Instant::now();
    let mut s = Scheduler::new(1);
    let run = only_start(&s.want(1, Some((7, pacing())), t));
    assert_eq!(s.freshness(7, t), Freshness::Waiting);
    let done = s.finished(run, t + SEC / 10);
    assert_eq!(
        done.deliveries[0].taken_at, t,
        "the snapshot is from the start"
    );
    assert_eq!(s.freshness(7, t + 15 * SEC), Freshness::Current);
    assert_eq!(s.freshness(7, t + 15 * SEC + SEC / 10), Freshness::Stale);
}

/// A small deterministic generator, so a failure replays.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, below: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % below
    }
}

/// The model's behaviours, sampled: consumers switching, time passing and
/// the server answering in any order, with every invariant checked after
/// every step, and each query's deliveries in order.
#[test]
fn random_behaviours_keep_every_invariant() {
    for seed in 0..200 {
        let mut rng = Lcg(seed);
        let t = Instant::now();
        let mut now = t;
        let mut s = Scheduler::new(1 + rng.next(3) as usize);
        let mut on_server: Vec<RunId> = Vec::new();
        let mut last_seq: BTreeMap<u8, u64> = BTreeMap::new();
        for _ in 0..300 {
            let before: Vec<(u8, Option<Duration>)> = (1..5).map(|q| (q, s.interval(q))).collect();
            let step = match rng.next(4) {
                0 => {
                    let query = match rng.next(5) {
                        0 => None,
                        q => Some((q as u8, pacing())),
                    };
                    s.want(rng.next(4) as u8, query, now)
                }
                1 if !on_server.is_empty() => {
                    let run = on_server.remove(rng.next(on_server.len() as u64) as usize);
                    s.finished(run, now)
                }
                _ => {
                    now += Duration::from_millis(rng.next(4000));
                    s.tick(now)
                }
            };
            on_server.extend(starts(&step).into_iter().map(|(run, _)| run));
            // 3. An interval changes only with its own query's delivery.
            for (q, was) in before {
                if let (Some(was), Some(now)) = (was, s.interval(q)) {
                    assert!(
                        was == now || step.deliveries.iter().any(|d| d.query == q),
                        "seed {seed}: {q}'s interval changed without its own answer"
                    );
                }
            }
            for d in &step.deliveries {
                let last = last_seq.insert(d.query, d.seq).unwrap_or(0);
                assert!(
                    d.seq > last,
                    "seed {seed}: {} delivered out of order",
                    d.query
                );
            }
            s.check_invariants();
        }
    }
}
