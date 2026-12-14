//! The database client. Every connection pgtop opens is a monitoring
//! session the server itself keeps in bounds: read-only, statement and lock
//! timeouts, an idle-in-transaction timeout, sent in the startup packet so
//! they hold from the first query, or set before first use where the server
//! refuses startup options (`connect.rs`). Sessions show in pg_stat_activity as
//! application_name pgtop. The pool caps how many there are.

use crate::credentials::Password;
use std::error::Error;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio_postgres::CancelToken;

use crate::cancel::{self, Session, SessionError};
use crate::config::{LimitsVia, RemoteConfig, SessionLimits, TlsConfig};
use crate::connect::{CredentialedManager, LimitedConnect, Resolution};

/// pgtop's connection pool: per-connection credentials, session limits.
pub type Pool = deadpool::managed::Pool<CredentialedManager>;
use crate::tls;

// Row types, re-exported so frontends needn't depend on pgtop-queries.
pub use pgtop_queries::queries::activity::ActiveConnections;
pub use pgtop_queries::queries::activity::HighIoTables;
pub use pgtop_queries::queries::activity::IdleInTransaction;
pub use pgtop_queries::queries::activity::LongRunningTransactions;
pub use pgtop_queries::queries::activity::SlowQueries;
pub use pgtop_queries::queries::activity::TempFileUsage;
pub use pgtop_queries::queries::blockers::BlockingChains;
pub use pgtop_queries::queries::health::{
    PreparedXacts, ReplicationSlots, WaitEvents, WraparoundRisk, XminHorizon,
};
pub use pgtop_queries::queries::largest_things::{LargestIndexes, LargestTables};
pub use pgtop_queries::queries::main::LockInfo;
pub use pgtop_queries::queries::saturation::{
    ConnectionHeadroom, DatabaseCounters, MaintenanceProgress, PgStatStatementsStatus,
    PgStatStatementsTop, ReplicationLag, WalArchiver,
};
pub use pgtop_queries::queries::session::SessionGuards;
pub use pgtop_queries::queries::stats::AutoVacuumStats;
pub use pgtop_queries::queries::stats::CheckpointStats;
pub use pgtop_queries::queries::stats::ConfigCheck;
pub use pgtop_queries::queries::stats::DatabaseSizes;
pub use pgtop_queries::queries::stats::IoStats;
pub use pgtop_queries::queries::stats::SchemaBySize;
pub use pgtop_queries::queries::stats::TableBloat;
pub use pgtop_queries::queries::stats::ToastStats;
pub use pgtop_queries::queries::top_bar_query::TopBarInfo;
pub use pgtop_queries::queries::upkeep::{
    ConfigFileAccess, InvalidIndexes, SequencesNearLimit, SettingProblem, UnusedIndexes,
    VacuumOverdue,
};

/// An error and its causes, one after another: a server error's
/// `Display` is only "db error", its message is in its source. A cause
/// whose text the message already holds (deadpool's errors repeat their
/// source's) isn't added again.
pub fn describe(e: &(dyn Error + 'static)) -> String {
    let mut text = e.to_string();
    let mut source = e.source();
    while let Some(cause) = source {
        let cause_text = cause.to_string();
        if !text.contains(&cause_text) {
            text.push_str(": ");
            text.push_str(&cause_text);
        }
        source = cause.source();
    }
    text
}

/// What the server sees as the client's name.
pub const APPLICATION_NAME: &str = "pgtop";

// Macro to generate repetitive query methods
macro_rules! define_query_method {
    ($method_name:ident, $return_type:ty, $query_path:path) => {
        pub async fn $method_name(&self) -> Result<Vec<$return_type>, Box<dyn Error>> {
            let session = self.session().await?;
            let rows = $query_path().bind(&session).all().await?;
            Ok(rows)
        }
    };
}

#[derive(Clone)]
pub struct DbClient {
    pub pool: Pool,
    tls: TlsConfig,
    limits_via: Resolution,
    /// Whether the server is Aurora: asked once, on the first top bar
    /// sample (top_bar.rs).
    pub(crate) aurora: Arc<OnceLock<bool>>,
}

pub use crate::connect::session_options;

impl DbClient {
    /// A pool for `remote`. Connections open lazily, on the first query.
    /// `password` is asked on each new connection.
    pub fn new(remote: &RemoteConfig, password: Password) -> Result<Self, Box<dyn Error>> {
        remote.auth.check(remote.tls.mode)?;
        let limits = &remote.limits;
        let connect_timeout = Duration::from_millis(limits.connect_timeout_ms.into());
        let mut pg = tokio_postgres::Config::new();
        pg.user(&remote.user)
            .host(&remote.host)
            .port(remote.port)
            .dbname(&remote.database)
            .application_name(APPLICATION_NAME)
            .ssl_mode(tls::pg_ssl_mode(remote.tls.mode))
            .connect_timeout(connect_timeout);
        let connect = LimitedConnect::new(tls::connector(&remote.tls)?, *limits, remote.limits_via);
        let limits_via = connect.resolution();
        // The password source and the connect each get the timeout.
        let manager = CredentialedManager::new(pg, password, connect_timeout, connect);
        let pool = Pool::builder(manager)
            .max_size(limits.pool_size)
            .wait_timeout(Some(connect_timeout))
            .create_timeout(Some(connect_timeout * 2))
            .recycle_timeout(Some(connect_timeout))
            .runtime(deadpool::Runtime::Tokio1)
            .build()?;
        Ok(DbClient {
            pool,
            tls: remote.tls.clone(),
            limits_via,
            aurora: Arc::new(OnceLock::new()),
        })
    }

    /// How this pool applies the session limits: None until an `auto`
    /// remote's first connection settles it.
    pub fn limits_applied_via(&self) -> Option<LimitsVia> {
        self.limits_via.applied_via()
    }

    /// Connect and confirm the server holds this session to `limits`: read
    /// only, and every configured timeout in force. A pooler that drops the
    /// startup options would otherwise leave pgtop running unbounded.
    pub async fn verify_session(
        &self,
        limits: &SessionLimits,
    ) -> Result<SessionGuards, Box<dyn Error>> {
        let Some(guards) = self.session_guards().await?.pop() else {
            return Err("the server returned no session settings".into());
        };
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
        if !missing.is_empty() {
            return Err(format!(
                "the server didn't apply pgtop's session limits ({}); \
                 is a connection pooler dropping startup options?",
                missing.join(", ")
            )
            .into());
        }
        Ok(guards)
    }

    // Generate all query methods using the macro
    define_query_method!(
        long_running_transactions,
        LongRunningTransactions,
        pgtop_queries::queries::activity::long_running_transactions
    );
    define_query_method!(
        active_connections,
        ActiveConnections,
        pgtop_queries::queries::activity::active_connections
    );
    define_query_method!(
        database_sizes,
        DatabaseSizes,
        pgtop_queries::queries::stats::database_sizes
    );
    define_query_method!(
        high_io_tables,
        HighIoTables,
        pgtop_queries::queries::activity::high_io_tables
    );
    define_query_method!(
        idle_in_transaction,
        IdleInTransaction,
        pgtop_queries::queries::activity::idle_in_transaction
    );
    define_query_method!(lock_info, LockInfo, pgtop_queries::queries::main::lock_info);
    define_query_method!(
        slow_queries,
        SlowQueries,
        pgtop_queries::queries::activity::slow_queries
    );
    define_query_method!(
        table_bloat,
        TableBloat,
        pgtop_queries::queries::stats::table_bloat
    );
    define_query_method!(
        temp_file_usage,
        TempFileUsage,
        pgtop_queries::queries::activity::temp_file_usage
    );
    define_query_method!(
        auto_vacuum_stats,
        AutoVacuumStats,
        pgtop_queries::queries::stats::auto_vacuum_stats
    );
    define_query_method!(
        checkpoint_stats,
        CheckpointStats,
        pgtop_queries::queries::stats::checkpoint_stats
    );
    define_query_method!(io_stats, IoStats, pgtop_queries::queries::stats::io_stats);
    define_query_method!(
        toast_stats,
        ToastStats,
        pgtop_queries::queries::stats::toast_stats
    );
    define_query_method!(
        top_bar_info,
        TopBarInfo,
        pgtop_queries::queries::top_bar_query::top_bar_info
    );
    define_query_method!(
        config_check,
        ConfigCheck,
        pgtop_queries::queries::stats::config_check
    );
    define_query_method!(
        schema_by_size,
        SchemaBySize,
        pgtop_queries::queries::stats::schema_by_size
    );
    define_query_method!(
        blocking_chains,
        BlockingChains,
        pgtop_queries::queries::blockers::blocking_chains
    );
    define_query_method!(
        largest_tables,
        LargestTables,
        pgtop_queries::queries::largest_things::largest_tables
    );
    define_query_method!(
        largest_indexes,
        LargestIndexes,
        pgtop_queries::queries::largest_things::largest_indexes
    );
    define_query_method!(
        wraparound_risk,
        WraparoundRisk,
        pgtop_queries::queries::health::wraparound_risk
    );
    define_query_method!(
        replication_slots,
        ReplicationSlots,
        pgtop_queries::queries::health::replication_slots
    );
    define_query_method!(
        xmin_horizon,
        XminHorizon,
        pgtop_queries::queries::health::xmin_horizon
    );
    define_query_method!(
        prepared_xacts,
        PreparedXacts,
        pgtop_queries::queries::health::prepared_xacts
    );
    define_query_method!(
        wait_events,
        WaitEvents,
        pgtop_queries::queries::health::wait_events
    );
    define_query_method!(
        connection_headroom,
        ConnectionHeadroom,
        pgtop_queries::queries::saturation::connection_headroom
    );
    define_query_method!(
        pg_stat_statements_status,
        PgStatStatementsStatus,
        pgtop_queries::queries::saturation::pg_stat_statements_status
    );
    define_query_method!(
        pg_stat_statements_top,
        PgStatStatementsTop,
        pgtop_queries::queries::saturation::pg_stat_statements_top
    );
    define_query_method!(
        replication_lag,
        ReplicationLag,
        pgtop_queries::queries::saturation::replication_lag
    );
    define_query_method!(
        wal_archiver,
        WalArchiver,
        pgtop_queries::queries::saturation::wal_archiver
    );
    define_query_method!(
        database_counters,
        DatabaseCounters,
        pgtop_queries::queries::saturation::database_counters
    );
    define_query_method!(
        maintenance_progress,
        MaintenanceProgress,
        pgtop_queries::queries::saturation::maintenance_progress
    );
    define_query_method!(
        invalid_indexes,
        InvalidIndexes,
        pgtop_queries::queries::upkeep::invalid_indexes
    );
    define_query_method!(
        unused_indexes,
        UnusedIndexes,
        pgtop_queries::queries::upkeep::unused_indexes
    );
    define_query_method!(
        sequences_near_limit,
        SequencesNearLimit,
        pgtop_queries::queries::upkeep::sequences_near_limit
    );
    define_query_method!(
        vacuum_overdue,
        VacuumOverdue,
        pgtop_queries::queries::upkeep::vacuum_overdue
    );
    define_query_method!(
        config_file_access,
        ConfigFileAccess,
        pgtop_queries::queries::upkeep::config_file_access
    );
    define_query_method!(
        settings_pending_restart,
        SettingProblem,
        pgtop_queries::queries::upkeep::settings_pending_restart
    );
    define_query_method!(
        file_settings_problems,
        SettingProblem,
        pgtop_queries::queries::upkeep::file_settings_problems
    );
    define_query_method!(
        hba_file_problems,
        SettingProblem,
        pgtop_queries::queries::upkeep::hba_file_problems
    );
    define_query_method!(
        ident_file_problems,
        SettingProblem,
        pgtop_queries::queries::upkeep::ident_file_problems
    );
    define_query_method!(
        session_guards,
        SessionGuards,
        pgtop_queries::queries::session::session_guards
    );
}

impl DbClient {
    /// A connection for one query. Inside a run (`with_cancel_slot`) its
    /// cancel token goes in the run's slot, and a run already cancelled
    /// gets none. Every query pgtop runs takes one of these.
    pub async fn session(&self) -> Result<Session, SessionError> {
        let client = self.pool.get().await.map_err(SessionError::Pool)?;
        cancel::arm(client)
    }

    /// Ask the server to cancel the query running on the connection
    /// `token` came from (the protocol's cancel request, on a connection of
    /// its own, with this remote's TLS). The server may have finished it
    /// already; either way the query's own future reports how it ended.
    pub async fn cancel(&self, token: CancelToken) -> Result<(), Box<dyn Error + Send + Sync>> {
        token.cancel_query(tls::connector(&self.tls)?).await?;
        Ok(())
    }

    /// The top statements from pg_stat_statements, or one row saying why
    /// there are none: the extension isn't created in this database, or its
    /// library isn't preloaded. Checked first, so a server without it shows
    /// the reason instead of logging an error at every refresh.
    pub async fn top_statements(&self) -> Result<Vec<PgStatStatementsTop>, Box<dyn Error>> {
        let Some(status) = self.pg_stat_statements_status().await?.pop() else {
            return Err("pg_stat_statements_status returned no row".into());
        };
        if !status.installed {
            return Ok(vec![statements_notice(STATEMENTS_NOT_INSTALLED)]);
        }
        if !status.loaded {
            return Ok(vec![statements_notice(STATEMENTS_NOT_LOADED)]);
        }
        self.pg_stat_statements_top().await
    }
}

impl DbClient {
    /// Configuration not in effect: settings waiting for a restart, file
    /// entries rejected, pg_hba.conf / pg_ident.conf lines with errors.
    /// Each file is read only if this role may (a query naming a function
    /// it can't execute fails outright); one it can't read gets a "not
    /// checked" row instead.
    pub async fn settings_not_in_effect(&self) -> Result<Vec<SettingProblem>, Box<dyn Error>> {
        let Some(access) = self.config_file_access().await?.pop() else {
            return Err("config_file_access returned no row".into());
        };
        let mut rows = if access.file_settings {
            self.file_settings_problems().await?
        } else {
            let mut pending = self.settings_pending_restart().await?;
            pending.push(not_checked("pg_show_all_file_settings()"));
            pending
        };
        if access.hba {
            rows.extend(self.hba_file_problems().await?);
        } else {
            rows.push(not_checked("pg_hba_file_rules()"));
        }
        if access.ident {
            rows.extend(self.ident_file_problems().await?);
        } else {
            rows.push(not_checked("pg_ident_file_mappings()"));
        }
        Ok(rows)
    }
}

fn not_checked(function: &str) -> SettingProblem {
    SettingProblem {
        kind: "not checked".to_owned(),
        name: function.to_owned(),
        current_value: String::new(),
        detail: format!("needs superuser or EXECUTE on {function}"),
    }
}

pub const STATEMENTS_NOT_INSTALLED: &str =
    "pg_stat_statements is not installed in this database: CREATE EXTENSION pg_stat_statements";
pub const STATEMENTS_NOT_LOADED: &str =
    "pg_stat_statements is not loaded: add it to shared_preload_libraries and restart";

/// A row that carries only a message, in the query column.
fn statements_notice(message: &str) -> PgStatStatementsTop {
    PgStatStatementsTop {
        top_by: String::new(),
        calls: 0,
        total_ms: 0.0,
        mean_ms: 0.0,
        rows: 0,
        shared_blks_read: 0,
        temp_blks_written: 0,
        query: message.to_owned(),
    }
}

#[cfg(test)]
#[path = "db_tests.rs"]
mod tests;
