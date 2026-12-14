//! The scheduler (`scheduler.rs`, `specs/Scheduler.tla`) against a real
//! server: it starts each run as a task with a cancel slot, cancels runs on
//! the server when the scheduler says so, and pairs each delivery with the
//! run's result. Frontends say what each consumer wants and call `tick`;
//! they never start a query themselves.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::cancel::{CancelSlot, with_cancel_slot};
use crate::config::SessionLimits;
use crate::db::DbClient;
use crate::scheduler::{Command, Freshness, Outcome, Pacing, RunId, Scheduler, Step};

/// Runs query `Q` on the server, giving its result `R`. Errors are part of
/// `R`: a run always finishes.
pub type Exec<Q, R> =
    Arc<dyn Fn(Q, DbClient) -> Pin<Box<dyn Future<Output = R> + Send>> + Send + Sync>;

/// What a query's consumers should show now.
#[derive(Debug)]
pub enum Update<Q, R> {
    /// The run answered; its snapshot is from `taken_at`.
    Answered {
        query: Q,
        result: R,
        taken_at: Instant,
    },
    /// The run passed its deadline and is being cancelled: keep showing the
    /// last answer, marked as such.
    TimedOut { query: Q, taken_at: Instant },
}

/// The pacing for a query refreshed every `base`, under `limits`: a slow one
/// backs off to at most 12 intervals (or 2 minutes), and a run gets the
/// server's statement_timeout plus the time to get a connection before the
/// scheduler gives up on it.
pub fn pacing(base: Duration, limits: &SessionLimits) -> Pacing {
    Pacing {
        base,
        max: (base * 12).max(Duration::from_secs(120)),
        deadline: Duration::from_millis(
            u64::from(limits.statement_timeout_ms) + u64::from(limits.connect_timeout_ms),
        ),
    }
}

pub struct Runner<C, Q, R> {
    scheduler: Scheduler<C, Q>,
    db: DbClient,
    exec: Exec<Q, R>,
    slots: BTreeMap<RunId, CancelSlot>,
    done_tx: UnboundedSender<(RunId, R)>,
    done_rx: UnboundedReceiver<(RunId, R)>,
}

impl<C, Q, R> Runner<C, Q, R>
where
    C: Ord + Copy,
    Q: Ord + Copy + Send + 'static,
    R: Send + 'static,
{
    /// At most `limits.concurrent_queries` runs at once, never more than the
    /// pool holds.
    pub fn new(db: DbClient, limits: &SessionLimits, exec: Exec<Q, R>) -> Self {
        let (done_tx, done_rx) = unbounded_channel();
        Runner {
            scheduler: Scheduler::new(limits.concurrent_queries.min(limits.pool_size)),
            db,
            exec,
            slots: BTreeMap::new(),
            done_tx,
            done_rx,
        }
    }

    /// `consumer` now shows `query`, or nothing. Must be called within the
    /// tokio runtime: it may start or cancel runs.
    pub fn want(&mut self, consumer: C, query: Option<(Q, Pacing)>) -> Vec<Update<Q, R>> {
        let step = self.scheduler.want(consumer, query, Instant::now());
        self.carry_out(step, None)
    }

    /// Collect finished runs and let time pass: what to show now.
    pub fn tick(&mut self) -> Vec<Update<Q, R>> {
        let mut updates = Vec::new();
        while let Ok((run, result)) = self.done_rx.try_recv() {
            self.slots.remove(&run);
            let step = self.scheduler.finished(run, Instant::now());
            updates.extend(self.carry_out(step, Some((run, result))));
        }
        let step = self.scheduler.tick(Instant::now());
        updates.extend(self.carry_out(step, None));
        updates
    }

    /// Whether the pool can connect now, or is waiting to try again.
    pub fn link_status(&self) -> crate::link::Status {
        self.db.link_status()
    }

    pub fn freshness(&self, query: Q) -> Freshness {
        self.scheduler.freshness(query, Instant::now())
    }

    /// Runs started and not yet finished (cancelled ones included).
    pub fn in_flight(&self) -> usize {
        self.slots.len()
    }

    fn carry_out(&mut self, step: Step<Q>, mut finished: Option<(RunId, R)>) -> Vec<Update<Q, R>> {
        for command in step.commands {
            match command {
                Command::Start { run, query } => {
                    let slot = CancelSlot::default();
                    self.slots.insert(run, slot.clone());
                    let work = (self.exec)(query, self.db.clone());
                    let done = self.done_tx.clone();
                    tokio::spawn(async move {
                        let result = with_cancel_slot(slot, work).await;
                        let _ = done.send((run, result));
                    });
                }
                Command::Cancel { run } => {
                    // No token: nothing of the run's is on the server now,
                    // and the slot stops it starting anything (db.rs).
                    let Some(token) = self.slots.get(&run).and_then(CancelSlot::cancel) else {
                        continue;
                    };
                    let db = self.db.clone();
                    tokio::spawn(async move {
                        let _ = db.cancel(token).await;
                    });
                }
            }
        }
        let mut updates = Vec::new();
        for delivery in step.deliveries {
            match delivery.outcome {
                Outcome::Answered => {
                    let Some((run, result)) = finished.take() else {
                        continue;
                    };
                    if run == delivery.run {
                        updates.push(Update::Answered {
                            query: delivery.query,
                            result,
                            taken_at: delivery.taken_at,
                        });
                    }
                }
                Outcome::TimedOut => updates.push(Update::TimedOut {
                    query: delivery.query,
                    taken_at: delivery.taken_at,
                }),
            }
        }
        updates
    }
}
