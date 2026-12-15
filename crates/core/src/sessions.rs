//! What a role sees of other sessions (#67). Without `pg_read_all_stats`
//! (which `pg_monitor` grants), `pg_stat_activity` shows other sessions'
//! queries as `<insufficient privilege>` and nulls their state, times and
//! wait events; `pg_stat_progress_*` and `pg_stat_statements` hide them too.
//! The panes built on those views then look nearly empty, which reads as an
//! idle server. neverlight-pgtop says so instead.

/// Whether this role reads other sessions in full.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sessions {
    /// A member of `pg_read_all_stats` (or a superuser).
    #[default]
    All,
    /// Only its own sessions in full.
    OwnOnly,
}

impl Sessions {
    pub fn from_read_all_stats(read_all_stats: bool) -> Self {
        if read_all_stats {
            Self::All
        } else {
            Self::OwnOnly
        }
    }
}

/// The `DbClient` methods whose rows hide other sessions' details without
/// `pg_read_all_stats`. A test reads `queries/*.sql`: every query reading
/// `pg_stat_activity`, `pg_stat_progress_*` or `pg_stat_statements` is
/// here, and nothing else.
pub const HIDDEN_WITHOUT_READ_ALL_STATS: &[&str] = &[
    "active_connections",
    "auto_vacuum_stats",
    "blocking_chains",
    "connection_headroom",
    "idle_in_transaction",
    "invalid_indexes",
    "lock_info",
    "long_running_transactions",
    "maintenance_progress",
    "slow_queries",
    "top_statements",
    "wait_events",
    "xmin_horizon",
];

/// Whether `method`'s rows hide other sessions' details from a role
/// without `pg_read_all_stats`.
pub fn hides_other_sessions(method: &str) -> bool {
    HIDDEN_WITHOUT_READ_ALL_STATS.contains(&method)
}

/// The grant that shows a role every session.
pub fn fix(user: &str) -> String {
    format!("GRANT pg_monitor TO {user}")
}

#[cfg(test)]
#[path = "sessions_tests.rs"]
mod tests;
