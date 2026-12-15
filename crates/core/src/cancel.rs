//! Cancelling a run on the server without hitting the wrong query. The
//! scheduler's runner (`runner.rs`) gives each run a `CancelSlot`; the run's
//! queries each take a `Session` (`DbClient::session`), which leaves its
//! connection's cancel token there.

use crate::connect::{ConnectError, CredentialedManager};
use neverlight_pgtop_queries::deadpool_postgres::ClientWrapper;

type Object = deadpool::managed::Object<CredentialedManager>;
pub(crate) type PoolError = deadpool::managed::PoolError<ConnectError>;
use std::error::Error;
use std::fmt;
use std::future::Future;
use std::ops::Deref;
use std::sync::{Arc, Mutex};
use tokio_postgres::CancelToken;

tokio::task_local! {
    static CANCEL: CancelSlot;
}

/// A run's cancel state, shared by the run's sessions and the scheduler.
/// A cancel request names a backend, not a query: one sent after the query
/// finished would cancel whatever that pooled connection runs next. So
/// taking the token and handing the connection back are both done under
/// this lock, and a connection that may have a cancel coming is closed,
/// never returned to the pool.
enum CancelState {
    /// No query on the server: before the first connection, between two.
    Idle,
    /// A query is running on the connection this token cancels.
    Running(CancelToken),
    /// The scheduler cancelled the run: no new query starts, and the
    /// connection in use (if any) is closed when it's released.
    Cancelled,
}

/// Where a run's sessions leave their connection's cancel token, so the
/// scheduler can cancel the run on the server (`DbClient::cancel`).
#[derive(Clone)]
pub struct CancelSlot(Arc<Mutex<CancelState>>);

impl Default for CancelSlot {
    fn default() -> Self {
        CancelSlot(Arc::new(Mutex::new(CancelState::Idle)))
    }
}

impl CancelSlot {
    /// Mark the run cancelled. The token to send if a query is running on
    /// the server; none if it isn't (or the run was cancelled already).
    pub fn cancel(&self) -> Option<CancelToken> {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match std::mem::replace(&mut *state, CancelState::Cancelled) {
            CancelState::Running(token) => Some(token),
            CancelState::Idle | CancelState::Cancelled => None,
        }
    }
}

/// Run `fut`, its sessions leaving their cancel tokens in `slot`.
pub async fn with_cancel_slot<F: Future>(slot: CancelSlot, fut: F) -> F::Output {
    CANCEL.scope(slot, fut).await
}

/// Why a session couldn't start.
#[derive(Debug)]
pub enum SessionError {
    /// No connection from the pool (its wait timeout, or connecting failed).
    Pool(PoolError),
    /// The run was cancelled before it got one.
    Cancelled,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionError::Pool(e) => write!(f, "{e}"),
            SessionError::Cancelled => write!(f, "cancelled before it started"),
        }
    }
}

impl Error for SessionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            SessionError::Pool(e) => Some(e),
            SessionError::Cancelled => None,
        }
    }
}

/// Whether `e` means neverlight-pgtop couldn't reach the server, rather than the
/// server answering with an error: no connection from the pool (refused
/// while the link is down, a failed connect, a timeout), or the connection
/// closing under the query. Frontends keep the last results then (#66).
///
/// A connection can also end with the server's FATAL as the query's reply,
/// before the client has seen the socket close: terminated or a fast
/// shutdown (57P01), a crash restart (57P02), starting up or recovering
/// (57P03). Those are unreachable too.
pub fn unreachable(e: &(dyn Error + 'static)) -> bool {
    let mut cause = Some(e);
    while let Some(e) = cause {
        if e.downcast_ref::<SessionError>()
            .is_some_and(|s| matches!(s, SessionError::Pool(_)))
            || e.downcast_ref::<PoolError>().is_some()
            || e.downcast_ref::<tokio_postgres::Error>()
                .is_some_and(|e| e.is_closed() || server_going_away(e))
        {
            return true;
        }
        cause = e.source();
    }
    false
}

/// The server ending this connection, or refusing connections for now.
fn server_going_away(e: &tokio_postgres::Error) -> bool {
    use tokio_postgres::error::SqlState;
    e.code().is_some_and(|code| {
        [
            SqlState::ADMIN_SHUTDOWN,
            SqlState::CRASH_SHUTDOWN,
            SqlState::CANNOT_CONNECT_NOW,
        ]
        .contains(code)
    })
}

/// A pooled connection for one query of a run (`DbClient::session`).
/// Released when dropped: back to the pool, or closed if the run was
/// cancelled while it held it.
pub struct Session {
    client: Option<Object>,
    slot: Option<CancelSlot>,
}

impl Deref for Session {
    type Target = ClientWrapper;
    fn deref(&self) -> &ClientWrapper {
        self.client.as_ref().expect("held until dropped")
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let Some(slot) = &self.slot else {
            return;
        };
        let mut state = slot.0.lock().unwrap_or_else(|e| e.into_inner());
        match *state {
            CancelState::Cancelled => {
                if let Some(client) = self.client.take() {
                    drop(Object::take(client));
                }
            }
            CancelState::Idle | CancelState::Running(_) => *state = CancelState::Idle,
        }
    }
}

/// Arm a session on `client`: inside a run (`with_cancel_slot`) its cancel
/// token goes in the run's slot, and a run already cancelled gets none.
pub(crate) fn arm(client: Object) -> Result<Session, SessionError> {
    let slot = CANCEL.try_with(CancelSlot::clone).ok();
    if let Some(slot) = &slot {
        let mut state = slot.0.lock().unwrap_or_else(|e| e.into_inner());
        match *state {
            CancelState::Cancelled => return Err(SessionError::Cancelled),
            CancelState::Idle | CancelState::Running(_) => {
                *state = CancelState::Running(client.cancel_token());
            }
        }
    }
    Ok(Session {
        client: Some(client),
        slot,
    })
}
