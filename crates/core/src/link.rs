//! Whether neverlight-pgtop may try to connect now (#66, `specs/Reconnect.tla`): a
//! pure state machine, like the scheduler, with no clock and no I/O. The
//! pool's manager (`connect.rs`) asks it before every connect and tells it
//! how each one went.
//!
//! Connected, the pool connects whenever it needs to. A failed connect, or
//! a new connection without its limits, takes the link down: connects are
//! refused at once, without touching the network, until the backoff runs
//! out; then one goes through, the probe. The backoff doubles from
//! `BASE` to `CAP` with each failure and starts again only once a connect
//! succeeds. The manager makes one attempt at a time, so a server coming
//! back sees one connect from neverlight-pgtop, not one per pane.

use std::fmt;
use std::time::{Duration, Instant};

/// The first wait after a failure.
pub const BASE: Duration = Duration::from_secs(1);
/// The longest wait.
pub const CAP: Duration = Duration::from_secs(30);

/// The highest level: the first whose nominal wait reaches `CAP`.
pub const MAX_LEVEL: u32 = {
    let mut level = 1;
    while BASE.as_millis() << (level - 1) < CAP.as_millis() {
        level += 1;
    }
    level
};

/// The wait at `level` before jitter: doubling from `BASE`, up to `CAP`.
fn nominal(level: u32) -> Duration {
    (BASE * 2u32.pow(level.clamp(1, MAX_LEVEL) - 1)).min(CAP)
}

/// How long to wait at `level` (1 to `MAX_LEVEL`), `jitter` in [0, 1):
/// from the level before's nominal wait (half of `BASE` at the first) up to
/// this level's. The shortest wait at a level is the longest at the one
/// before, so the wait never shrinks while the link stays down, whatever
/// the jitter, at the cap too.
pub fn wait(level: u32, jitter: f64) -> Duration {
    let level = level.clamp(1, MAX_LEVEL);
    let longest = nominal(level);
    let shortest = if level == 1 {
        longest / 2
    } else {
        nominal(level - 1)
    };
    shortest + (longest - shortest).mul_f64(jitter.clamp(0.0, 1.0))
}

/// What the link is, as the top bar shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Connected,
    /// Down: `attempt` failed connects in a row, the next one allowed in
    /// `next_in` (zero once it's allowed), and why the last one failed.
    Reconnecting {
        attempt: u32,
        next_in: Duration,
        cause: String,
    },
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::Connected => write!(f, "connected"),
            Status::Reconnecting {
                attempt,
                next_in,
                cause,
            } => {
                let secs = next_in.as_secs_f64().ceil();
                if secs > 0.0 {
                    write!(
                        f,
                        "reconnecting (attempt {attempt}, next in {secs}s): {cause}"
                    )
                } else {
                    write!(f, "reconnecting (attempt {attempt}): {cause}")
                }
            }
        }
    }
}

/// A connect refused because the link is down and its backoff hasn't run
/// out: nothing was sent to the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused(pub Status);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for Refused {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Connected,
    Down {
        level: u32,
        next_at: Instant,
        cause: String,
    },
}

#[derive(Debug, Clone)]
pub struct Link {
    state: State,
}

impl Default for Link {
    fn default() -> Self {
        Link {
            state: State::Connected,
        }
    }
}

impl Link {
    /// May a connect go now? Connected, yes; down, only once the backoff
    /// has run out.
    pub fn may_connect(&self, now: Instant) -> Result<(), Refused> {
        match &self.state {
            State::Down { next_at, .. } if now < *next_at => Err(Refused(self.status(now))),
            _ => Ok(()),
        }
    }

    /// A connect worked, its limits checked: the link is up, and the
    /// backoff starts over.
    pub fn succeeded(&mut self) {
        self.state = State::Connected;
    }

    /// A connect failed (or its connection lacked the limits): down, one
    /// level further, waiting `wait(level, jitter)` from `now`.
    pub fn failed(&mut self, now: Instant, cause: String, jitter: f64) {
        let level = match &self.state {
            State::Connected => 1,
            State::Down { level, .. } => (level + 1).min(MAX_LEVEL),
        };
        self.state = State::Down {
            level,
            next_at: now + wait(level, jitter),
            cause,
        };
    }

    pub fn status(&self, now: Instant) -> Status {
        match &self.state {
            State::Connected => Status::Connected,
            State::Down {
                level,
                next_at,
                cause,
            } => Status::Reconnecting {
                attempt: *level,
                next_in: next_at.saturating_duration_since(now),
                cause: cause.clone(),
            },
        }
    }

    /// The backoff level: 0 connected, 1 to `MAX_LEVEL` down.
    pub fn level(&self) -> u32 {
        match &self.state {
            State::Connected => 0,
            State::Down { level, .. } => *level,
        }
    }
}

/// A number in [0, 1) for the backoff's jitter, different each call: from
/// the standard library's per-process random hash keys and the clock, so
/// two neverlight-pgtop processes started together don't retry in step.
/// Not cryptographic.
pub fn jitter() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u128(Instant::now().elapsed().as_nanos());
    if let Ok(since) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        hasher.write_u128(since.as_nanos());
    }
    (hasher.finish() >> 11) as f64 / (1u64 << 53) as f64
}

#[cfg(test)]
#[path = "link_tests.rs"]
mod tests;
