//! When each query neverlight-pgtop shows runs: the state machine `specs/Scheduler.tla`
//! models and TLC checks (`just check-specs`). Pure: no clock, no I/O. The
//! caller feeds it events (a consumer wants a query, time passes, a run
//! finished) with the time they happened, and carries out the commands it
//! returns (start a run, cancel one) and the deliveries (a result or a
//! timeout for a query's consumers).
//!
//! The model's invariants, kept here and tested in `scheduler_tests.rs`:
//! 1. At most `budget` runs on the server, counting cancelled ones the
//!    server hasn't confirmed ended.
//! 2. Consumers of the same query share its run: never two at once.
//! 3. A query's interval follows its own cost only.
//! 4. A query is queued at most once and never while on the server.
//! 5. The queue is FIFO: every wanted query gets its turn.
//! 6. A query nobody wants leaves the queue, and its run is cancelled.
//! 7. Only a query's latest run is delivered; results carry when they were
//!    taken, and one older than `stale_after` intervals is stale.

use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

/// How a query is paced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pacing {
    /// The interval while the query is cheap.
    pub base: Duration,
    /// The longest a slow query's interval grows to.
    pub max: Duration,
    /// A run still going after this is cancelled and reported timed out.
    pub deadline: Duration,
}

/// A run's interval is this many times its duration, if that's longer than
/// the base: a query taking 2 s runs at most every 8 s.
pub const COST_FACTOR: u32 = 4;

/// A result older than this many of its query's intervals is stale.
pub const STALE_AFTER_INTERVALS: u32 = 3;

/// Which run a command or a finish is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command<Q> {
    /// Run `query` on the server; report how it ended with `finished(run, ..)`.
    Start { run: RunId, query: Q },
    /// Ask the server to cancel `run` (pg_cancel_backend). Its slot stays
    /// taken until `finished(run, ..)`: until then the outcome is unknown.
    Cancel { run: RunId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The run returned (rows or an error from the server): the caller has
    /// it, keyed by `RunId`.
    Answered,
    /// The run passed its deadline and is being cancelled.
    TimedOut,
}

/// Something for a query's consumers: show the run's answer, or that it
/// timed out. `seq` orders deliveries of one query; `taken_at` is when the
/// run started, which is when its snapshot of the server is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery<Q> {
    pub query: Q,
    pub run: RunId,
    pub seq: u64,
    pub taken_at: Instant,
    pub outcome: Outcome,
}

/// What a step asks of the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step<Q> {
    pub commands: Vec<Command<Q>>,
    pub deliveries: Vec<Delivery<Q>>,
}

impl<Q> Default for Step<Q> {
    fn default() -> Self {
        Step {
            commands: Vec::new(),
            deliveries: Vec::new(),
        }
    }
}

/// How current what a query's consumers see is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// Nothing delivered yet.
    Waiting,
    Current,
    /// Older than `STALE_AFTER_INTERVALS` intervals: show it as such.
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunState {
    Running,
    /// Cancel sent; the server may still be executing it.
    Cancelling,
}

#[derive(Debug, Clone)]
struct Run<Q> {
    query: Q,
    seq: u64,
    started: Instant,
    state: RunState,
}

#[derive(Debug, Clone)]
struct QueryState {
    pacing: Pacing,
    interval: Duration,
    due_at: Instant,
    due: bool,
    /// The seq of the latest run started.
    latest: u64,
    /// When the last delivered run's snapshot was taken.
    shown: Option<Instant>,
}

#[derive(Debug, Clone)]
pub struct Scheduler<C, Q> {
    budget: usize,
    wants: BTreeMap<C, Q>,
    queries: BTreeMap<Q, QueryState>,
    queue: VecDeque<Q>,
    inflight: BTreeMap<RunId, Run<Q>>,
    next_run: u64,
}

impl<C: Ord + Copy, Q: Ord + Copy> Scheduler<C, Q> {
    /// `budget`: the most runs neverlight-pgtop may have on the server at once.
    pub fn new(budget: usize) -> Self {
        Scheduler {
            budget: budget.max(1),
            wants: BTreeMap::new(),
            queries: BTreeMap::new(),
            queue: VecDeque::new(),
            inflight: BTreeMap::new(),
            next_run: 0,
        }
    }

    fn wanted(&self, query: Q) -> bool {
        self.wants.values().any(|&q| q == query)
    }

    fn in_flight(&self, query: Q) -> bool {
        self.inflight.values().any(|r| r.query == query)
    }

    /// `consumer` now shows `query` (paced by `pacing`, which replaces any
    /// pacing it had), or nothing. A query
    /// nobody wants any more leaves the queue and its run is cancelled:
    /// Switch in the model.
    pub fn want(&mut self, consumer: C, query: Option<(Q, Pacing)>, now: Instant) -> Step<Q> {
        let old = match query {
            Some((q, pacing)) => {
                let state = self.queries.entry(q).or_insert_with(|| QueryState {
                    pacing,
                    interval: pacing.base,
                    due_at: now,
                    due: false,
                    latest: 0,
                    shown: None,
                });
                // The user changed the refresh interval: the latest pacing
                // holds, and the interval stays within it.
                state.pacing = pacing;
                state.interval = state
                    .interval
                    .clamp(pacing.base, pacing.max.max(pacing.base));
                self.wants.insert(consumer, q)
            }
            None => self.wants.remove(&consumer),
        };
        let mut step = Step::default();
        if let Some(old) = old
            && !self.wanted(old)
        {
            self.queue.retain(|&q| q != old);
            for (&run, r) in self.inflight.iter_mut() {
                if r.query == old && r.state == RunState::Running {
                    r.state = RunState::Cancelling;
                    step.commands.push(Command::Cancel { run });
                }
            }
        }
        self.advance(now, &mut step);
        step
    }

    /// Time has passed: timers fire, runs past their deadline are cancelled,
    /// due queries queue and free slots start them.
    pub fn tick(&mut self, now: Instant) -> Step<Q> {
        let mut step = Step::default();
        self.advance(now, &mut step);
        step
    }

    /// The server finished `run`: answered, failed, or ended after a cancel.
    /// A running run's answer is delivered (if it's the query's latest) and
    /// its cost sets the next interval; a cancelled run's is discarded, and
    /// only now is its slot free. Complete and Confirm in the model.
    pub fn finished(&mut self, run: RunId, now: Instant) -> Step<Q> {
        let mut step = Step::default();
        let Some(r) = self.inflight.remove(&run) else {
            return step;
        };
        if let Some(state) = self.queries.get_mut(&r.query) {
            if r.state == RunState::Running {
                let cost = now.saturating_duration_since(r.started) * COST_FACTOR;
                state.interval =
                    cost.clamp(state.pacing.base, state.pacing.max.max(state.pacing.base));
                if r.seq == state.latest {
                    state.shown = Some(r.started);
                    step.deliveries.push(Delivery {
                        query: r.query,
                        run,
                        seq: r.seq,
                        taken_at: r.started,
                        outcome: Outcome::Answered,
                    });
                }
            }
            state.due = false;
            state.due_at = now + state.interval;
        }
        self.advance(now, &mut step);
        step
    }

    /// How current `query`'s last delivery is at `now`.
    pub fn freshness(&self, query: Q, now: Instant) -> Freshness {
        let Some(state) = self.queries.get(&query) else {
            return Freshness::Waiting;
        };
        let Some(taken_at) = state.shown else {
            return Freshness::Waiting;
        };
        if now.saturating_duration_since(taken_at) > state.interval * STALE_AFTER_INTERVALS {
            Freshness::Stale
        } else {
            Freshness::Current
        }
    }

    /// The model's other actions, as far as they go at `now`.
    fn advance(&mut self, now: Instant, step: &mut Step<Q>) {
        // Timeout: past the deadline, cancel and tell the consumers. The
        // query backs off to its longest interval.
        for (&run, r) in self.inflight.iter_mut() {
            let Some(state) = self.queries.get_mut(&r.query) else {
                continue;
            };
            if r.state == RunState::Running
                && now.saturating_duration_since(r.started) >= state.pacing.deadline
            {
                r.state = RunState::Cancelling;
                state.interval = state.pacing.max.max(state.pacing.base);
                step.commands.push(Command::Cancel { run });
                if r.seq == state.latest {
                    step.deliveries.push(Delivery {
                        query: r.query,
                        run,
                        seq: r.seq,
                        taken_at: r.started,
                        outcome: Outcome::TimedOut,
                    });
                }
            }
        }
        // Forget queries nobody wants and nothing runs.
        let idle: Vec<Q> = self
            .queries
            .keys()
            .copied()
            .filter(|&q| !self.wanted(q) && !self.in_flight(q))
            .collect();
        for q in idle {
            self.queries.remove(&q);
        }
        // Timer and Enqueue: a wanted query whose time has come is due, and
        // queues once if it isn't queued or on the server already.
        let wanted: Vec<Q> = self.queries.keys().copied().collect();
        for q in wanted {
            if !self.wanted(q) {
                continue;
            }
            let on_server = self.in_flight(q);
            let queued = self.queue.contains(&q);
            let Some(state) = self.queries.get_mut(&q) else {
                continue;
            };
            if now >= state.due_at {
                state.due = true;
            }
            if state.due && !on_server && !queued {
                state.due = false;
                self.queue.push_back(q);
            }
        }
        // Dispatch: oldest first, while a slot is free. Cancelling runs
        // hold theirs.
        while self.inflight.len() < self.budget {
            let Some(q) = self.queue.pop_front() else {
                break;
            };
            let Some(state) = self.queries.get_mut(&q) else {
                continue;
            };
            self.next_run += 1;
            let run = RunId(self.next_run);
            state.latest = self.next_run;
            self.inflight.insert(
                run,
                Run {
                    query: q,
                    seq: self.next_run,
                    started: now,
                    state: RunState::Running,
                },
            );
            step.commands.push(Command::Start { run, query: q });
        }
    }

    /// The model's invariants, checked against this state (tests).
    #[cfg(test)]
    pub(crate) fn check_invariants(&self) {
        assert!(self.inflight.len() <= self.budget, "1. over budget");
        let mut on_server: Vec<Q> = self.inflight.values().map(|r| r.query).collect();
        on_server.sort();
        let total = on_server.len();
        on_server.dedup();
        assert_eq!(on_server.len(), total, "2. a query runs twice");
        let mut queued: Vec<Q> = self.queue.iter().copied().collect();
        queued.sort();
        let total = queued.len();
        queued.dedup();
        assert_eq!(queued.len(), total, "4. queued twice");
        assert!(
            self.queue.iter().all(|&q| !self.in_flight(q)),
            "4. queued while on the server"
        );
        assert!(
            self.queue.iter().all(|&q| self.wanted(q)),
            "6. queued and unwanted"
        );
        assert!(
            self.inflight
                .values()
                .all(|r| r.state == RunState::Cancelling || self.wanted(r.query)),
            "6. running and unwanted"
        );
        assert!(
            self.inflight.values().all(|r| self
                .queries
                .get(&r.query)
                .is_some_and(|s| s.latest == r.seq)),
            "7. a run superseded"
        );
    }

    #[cfg(test)]
    pub(crate) fn interval(&self, query: Q) -> Option<Duration> {
        self.queries.get(&query).map(|s| s.interval)
    }

    #[cfg(test)]
    pub(crate) fn queue_len(&self) -> usize {
        self.queue.len()
    }

    #[cfg(test)]
    pub(crate) fn in_flight_count(&self) -> usize {
        self.inflight.len()
    }
}

#[cfg(test)]
#[path = "scheduler_tests.rs"]
mod tests;
