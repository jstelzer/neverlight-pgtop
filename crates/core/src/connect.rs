//! How the pool opens a connection, and how its session limits get there
//! (#64). The startup packet's `options` holds them from the first
//! statement, but RDS Proxy and pgbouncer refuse any startup options. There
//! the same limits are set with `SET` before the connection is handed out.
//! `LimitsVia::Auto` tries the startup packet and, on that refusal, uses
//! `SET` from then on. However they got there, `DbClient::verify_session`
//! refuses a session that doesn't report them in effect. The pool's
//! manager (`CredentialedManager`) asks for the password on every new
//! connection (#65), checks every new connection's limits before the pool
//! hands it out, and asks the link (`link.rs`, #66) before connecting: one
//! attempt at a time, none while the link is down and backing off.

use crate::config::{LimitsVia, SessionLimits};
use crate::credentials::{CredentialError, Password};
use crate::link::{Link, Refused};
use deadpool::managed::{Manager, Metrics, RecycleError, RecycleResult};
use neverlight_pgtop_queries::deadpool_postgres::ClientWrapper;
use neverlight_pgtop_queries::queries::session::SessionGuards;
use std::fmt;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tokio::task::JoinHandle;
use tokio_postgres::error::SqlState;
use tokio_postgres::{Client, Config, Error};
use tokio_postgres_rustls::MakeRustlsConnect;

/// The `options` startup parameter: server settings for every session.
pub fn session_options(limits: &SessionLimits) -> String {
    format!(
        "-c default_transaction_read_only=on -c statement_timeout={} -c lock_timeout={} \
         -c idle_in_transaction_session_timeout={}",
        limits.statement_timeout_ms, limits.lock_timeout_ms, limits.idle_in_transaction_ms
    )
}

/// The same limits as `SET`s, for a server that refuses startup options.
pub fn session_sets(limits: &SessionLimits) -> String {
    format!(
        "SET default_transaction_read_only = on; SET statement_timeout = {}; \
         SET lock_timeout = {}; SET idle_in_transaction_session_timeout = {}",
        limits.statement_timeout_ms, limits.lock_timeout_ms, limits.idle_in_transaction_ms
    )
}

/// Whether a failed connect is the server refusing startup options rather
/// than anything else (a password, TLS, a missing database), which must
/// not make neverlight-pgtop try another way. RDS Proxy says "Feature not supported:
/// ... command-line options"; pgbouncer "unsupported startup parameter in
/// options". The message matters: pgbouncer reports a wrong password with
/// the same SQLSTATE (08P01).
pub fn refuses_options(error: &Error) -> bool {
    error.as_db_error().is_some_and(|db| {
        matches!(
            *db.code(),
            SqlState::FEATURE_NOT_SUPPORTED | SqlState::PROTOCOL_VIOLATION
        ) && db.message().contains("option")
    })
}

const UNKNOWN: u8 = 0;
const STARTUP: u8 = 1;
const SET: u8 = 2;

/// How the pool applies the limits, shared by its connector and the
/// `DbClient`: `Auto` starts unresolved and settles on its first connect.
#[derive(Clone)]
pub struct Resolution(Arc<AtomicU8>);

impl Resolution {
    fn new(via: LimitsVia) -> Self {
        Resolution(Arc::new(AtomicU8::new(match via {
            LimitsVia::Auto => UNKNOWN,
            LimitsVia::Startup => STARTUP,
            LimitsVia::Set => SET,
        })))
    }

    /// How the limits are applied now: None while `Auto` hasn't connected.
    pub fn applied_via(&self) -> Option<LimitsVia> {
        match self.0.load(Ordering::Acquire) {
            STARTUP => Some(LimitsVia::Startup),
            SET => Some(LimitsVia::Set),
            _ => None,
        }
    }
}

/// The limits `guards` shows missing from a session held to `limits`:
/// read-only, and each configured timeout. Every new connection is checked
/// (`LimitedConnect::verify`), and `DbClient::verify_session` at startup.
pub fn missing_limits(guards: &SessionGuards, limits: &SessionLimits) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if guards.read_only != "on" || guards.transaction_read_only != "on" {
        missing.push("read-only");
    }
    for (name, configured, actual) in [
        (
            "statement_timeout",
            limits.statement_timeout_ms,
            &guards.statement_timeout,
        ),
        ("lock_timeout", limits.lock_timeout_ms, &guards.lock_timeout),
        (
            "idle_in_transaction_session_timeout",
            limits.idle_in_transaction_ms,
            &guards.idle_in_transaction_timeout,
        ),
    ] {
        if configured != 0 && actual == "0" {
            missing.push(name);
        }
    }
    missing
}

/// What neverlight-pgtop says when a server doesn't hold a session to its limits.
pub fn limits_not_applied(missing: &[&str]) -> String {
    format!(
        "the server didn't apply neverlight-pgtop's session limits ({}); \
         is a connection pooler dropping startup options?",
        missing.join(", ")
    )
}

/// The pool's connector: TLS, the limits, and how they're applied.
pub(crate) struct LimitedConnect {
    tls: MakeRustlsConnect,
    limits: SessionLimits,
    resolved: Resolution,
}

impl LimitedConnect {
    pub fn new(tls: MakeRustlsConnect, limits: SessionLimits, via: LimitsVia) -> Self {
        LimitedConnect {
            tls,
            limits,
            resolved: Resolution::new(via),
        }
    }

    pub fn resolution(&self) -> Resolution {
        self.resolved.clone()
    }

    async fn open(&self, config: &Config, via: u8) -> Result<(Client, JoinHandle<()>), Error> {
        let mut config = config.clone();
        if via == STARTUP {
            config.options(session_options(&self.limits));
        }
        let (client, connection) = config.connect(self.tls.clone()).await?;
        let task = tokio::spawn(async move {
            // The client sees a dropped connection on its next query.
            let _closed = connection.await;
        });
        if via == SET
            && let Err(e) = client.batch_execute(&session_sets(&self.limits)).await
        {
            // Never handed out without its limits.
            task.abort();
            return Err(e);
        }
        Ok((client, task))
    }

    /// Whether `client`'s session holds the limits: read-only and every
    /// configured timeout in force, however they got there.
    async fn verify(&self, client: &Client) -> Result<(), ConnectError> {
        let guards = neverlight_pgtop_queries::queries::session::session_guards()
            .bind(client)
            .all()
            .await
            .map_err(ConnectError::Postgres)?;
        let Some(guards) = guards.first() else {
            return Err(ConnectError::Limits(
                "the server returned no session settings".to_string(),
            ));
        };
        let missing = missing_limits(guards, &self.limits);
        if missing.is_empty() {
            Ok(())
        } else {
            Err(ConnectError::Limits(limits_not_applied(&missing)))
        }
    }
}

impl LimitedConnect {
    /// One connection with its limits, `config` holding the password.
    async fn connect(&self, config: &Config) -> Result<(Client, JoinHandle<()>), Error> {
        let resolved = &self.resolved.0;
        match resolved.load(Ordering::Acquire) {
            UNKNOWN => match self.open(config, STARTUP).await {
                Ok(connected) => {
                    resolved.store(STARTUP, Ordering::Release);
                    Ok(connected)
                }
                Err(e) if refuses_options(&e) => {
                    resolved.store(SET, Ordering::Release);
                    self.open(config, SET).await
                }
                Err(e) => Err(e),
            },
            via => self.open(config, via).await,
        }
    }
}

/// Why the pool couldn't open a connection.
#[derive(Debug)]
pub enum ConnectError {
    /// No password from the remote's source.
    Credentials(CredentialError),
    /// The server (or TLS, or the network) refused it.
    Postgres(Error),
    /// Connected, but the session doesn't hold neverlight-pgtop's limits: closed, never
    /// used.
    Limits(String),
    /// The link is down and backing off: nothing was sent.
    Refused(Refused),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectError::Credentials(e) => write!(f, "{e}"),
            ConnectError::Postgres(e) => write!(f, "{e}"),
            ConnectError::Limits(why) => write!(f, "{why}"),
            ConnectError::Refused(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ConnectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConnectError::Credentials(e) => Some(e),
            ConnectError::Postgres(e) => e.source(),
            ConnectError::Limits(_) => None,
            ConnectError::Refused(e) => Some(e),
        }
    }
}

/// The link, whatever a panicking holder left: its state is a value,
/// always whole.
pub(crate) fn lock(link: &Mutex<Link>) -> MutexGuard<'_, Link> {
    link.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One connect attempt, holding the turn: it tells the link how it went,
/// and if it's dropped unfinished (the pool's create timeout) that counts
/// as a failure, so a server that hangs connects is backed off from too.
struct Attempt<'a> {
    link: &'a Mutex<Link>,
    done: bool,
}

impl Attempt<'_> {
    fn succeeded(mut self) {
        lock(self.link).succeeded();
        self.done = true;
    }

    fn failed(mut self, cause: String) {
        lock(self.link).failed(Instant::now(), cause, crate::link::jitter());
        self.done = true;
    }
}

impl Drop for Attempt<'_> {
    fn drop(&mut self) {
        if !self.done {
            let cause = "no connection before the timeout".to_string();
            lock(self.link).failed(Instant::now(), cause, crate::link::jitter());
        }
    }
}

/// The pool's manager: asks the remote's password source on every new
/// connection (a token or a command's output may have changed since the
/// last), then connects with the limits. A pooled connection is reused as
/// long as it's open.
pub struct CredentialedManager {
    config: Config,
    password: Password,
    /// How long the password source may take.
    password_timeout: Duration,
    connect: LimitedConnect,
    link: Arc<Mutex<Link>>,
    /// Held for each attempt: one at a time.
    turn: tokio::sync::Mutex<()>,
}

impl CredentialedManager {
    pub(crate) fn new(
        config: Config,
        password: Password,
        password_timeout: Duration,
        connect: LimitedConnect,
        link: Arc<Mutex<Link>>,
    ) -> Self {
        CredentialedManager {
            config,
            password,
            password_timeout,
            connect,
            link,
            turn: tokio::sync::Mutex::new(()),
        }
    }

    fn may_connect(&self) -> Result<(), ConnectError> {
        lock(&self.link)
            .may_connect(Instant::now())
            .map_err(ConnectError::Refused)
    }

    /// The password, a connection with its limits, and their check.
    async fn attempt(&self) -> Result<ClientWrapper, ConnectError> {
        let password = self
            .password
            .get(self.password_timeout)
            .await
            .map_err(ConnectError::Credentials)?;
        let mut config = self.config.clone();
        config.password(password);
        let (client, task) = self
            .connect
            .connect(&config)
            .await
            .map_err(ConnectError::Postgres)?;
        if let Err(e) = self.connect.verify(&client).await {
            task.abort();
            return Err(e);
        }
        Ok(ClientWrapper::new(client, task))
    }
}

impl Manager for CredentialedManager {
    type Type = ClientWrapper;
    type Error = ConnectError;

    /// Refused at once while the link backs off; otherwise wait for the
    /// turn, ask again (the attempt before may just have failed), and try.
    async fn create(&self) -> Result<ClientWrapper, ConnectError> {
        self.may_connect()?;
        let _turn = self.turn.lock().await;
        self.may_connect()?;
        let attempt = Attempt {
            link: &self.link,
            done: false,
        };
        match self.attempt().await {
            Ok(client) => {
                attempt.succeeded();
                Ok(client)
            }
            Err(e) => {
                attempt.failed(crate::db::describe(&e));
                Err(e)
            }
        }
    }

    async fn recycle(
        &self,
        client: &mut ClientWrapper,
        _: &Metrics,
    ) -> RecycleResult<ConnectError> {
        if client.is_closed() {
            return Err(RecycleError::message("connection closed"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "connect_tests.rs"]
mod tests;
