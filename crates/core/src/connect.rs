//! How the pool opens a connection, and how its session limits get there
//! (#64). The startup packet's `options` holds them from the first
//! statement, but RDS Proxy and pgbouncer refuse any startup options. There
//! the same limits are set with `SET` before the connection is handed out.
//! `LimitsVia::Auto` tries the startup packet and, on that refusal, uses
//! `SET` from then on. However they got there, `DbClient::verify_session`
//! refuses a session that doesn't report them in effect. The pool's
//! manager (`CredentialedManager`) asks for the password on every new
//! connection (#65).

use crate::config::{LimitsVia, SessionLimits};
use crate::credentials::{CredentialError, Password};
use deadpool::managed::{Manager, Metrics, RecycleError, RecycleResult};
use pgtop_queries::deadpool_postgres::ClientWrapper;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;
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
/// not make pgtop try another way. RDS Proxy says "Feature not supported:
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
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectError::Credentials(e) => write!(f, "{e}"),
            ConnectError::Postgres(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ConnectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConnectError::Credentials(e) => Some(e),
            ConnectError::Postgres(e) => e.source(),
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
}

impl CredentialedManager {
    pub(crate) fn new(
        config: Config,
        password: Password,
        password_timeout: Duration,
        connect: LimitedConnect,
    ) -> Self {
        CredentialedManager {
            config,
            password,
            password_timeout,
            connect,
        }
    }
}

impl Manager for CredentialedManager {
    type Type = ClientWrapper;
    type Error = ConnectError;

    async fn create(&self) -> Result<ClientWrapper, ConnectError> {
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
        Ok(ClientWrapper::new(client, task))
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
