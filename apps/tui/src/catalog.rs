//! Every query the TUI can show, once: its variant, row type, display name,
//! the `DbClient` method that runs it, and the row's fields in column order.
//! Adding a query is one entry here (plus where it appears: a tab in
//! `query_system.rs`, or the Queries modal).

use crate::query_system::{QueryInfo, QueryRegistry};
use neverlight_pgtop_core::db::DbClient;

/// A row as display strings, one per column, in `field_metadata` order.
pub trait RowStrings {
    fn to_strings(&self) -> Vec<String>;
    fn field_metadata() -> &'static [neverlight_pgtop_queries::types::FieldMetadata];
}

macro_rules! catalog {
    ($($variant:ident: $row:ident, $name:literal, $method:ident, [$($field:ident),* $(,)?];)*) => {
        #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum PredefinedQuery {
            $($variant),*
        }

        impl PredefinedQuery {
            pub const ALL: &[PredefinedQuery] = &[$(Self::$variant),*];

            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name),*
                }
            }

            /// The name layouts use: the `DbClient` method's.
            pub fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($method)),*
                }
            }

            pub fn from_key(key: &str) -> Option<PredefinedQuery> {
                Self::ALL.iter().copied().find(|q| q.key() == key)
            }

            /// The fields this entry renders, for the test that they're the
            /// generated row's columns in order.
            #[cfg(test)]
            fn rendered_fields(self) -> &'static [&'static str] {
                match self {
                    $(Self::$variant => &[$(stringify!($field)),*]),*
                }
            }
        }

        $(
            impl RowStrings for neverlight_pgtop_core::db::$row {
                fn to_strings(&self) -> Vec<String> {
                    vec![$(self.$field.to_string()),*]
                }

                fn field_metadata() -> &'static [neverlight_pgtop_queries::types::FieldMetadata] {
                    neverlight_pgtop_core::db::$row::field_metadata()
                }
            }
        )*

        /// The generated row type's columns for `query`.
        #[cfg(test)]
        pub fn field_metadata(query: PredefinedQuery) -> &'static [neverlight_pgtop_queries::types::FieldMetadata] {
            match query {
                $(PredefinedQuery::$variant => neverlight_pgtop_core::db::$row::field_metadata()),*
            }
        }

        pub fn register_all(registry: &mut QueryRegistry) {
            $(
                registry.register(
                    PredefinedQuery::$variant,
                    QueryInfo {
                        name: $name,
                        loading_message: concat!("Loading ", $name, "..."),
                    },
                    |client: DbClient| async move {
                        client.$method().await.map_err(|e| {
                            let why = neverlight_pgtop_core::db::describe(e.as_ref());
                            if neverlight_pgtop_core::db::unreachable(e.as_ref()) {
                                Box::new(crate::query_system::Offline(why)) as _
                            } else {
                                why.into()
                            }
                        })
                    },
                );
            )*
        }
    };
}

catalog! {
    ActiveConnections: ActiveConnections, "Active Connections", active_connections,
        [datname, usename, client_addr, application_name, state, query_start, query];
    LockInfo: LockInfo, "Lock Info", lock_info,
        [pid, age, usename, query, mode, locktype, granted];
    DatabaseSizes: DatabaseSizes, "Database Sizes", database_sizes,
        [datname, size_bytes];
    SlowQueries: SlowQueries, "Slow Queries", slow_queries,
        [pid, usename, datname, state, query_start, duration, query];
    LongRunningTransactions: LongRunningTransactions, "Long Running Transactions",
        long_running_transactions,
        [datname, pid, usename, state, backend_xmin, xact_start];
    IdleInTransaction: IdleInTransaction, "Idle in Transaction", idle_in_transaction,
        [datname, pid, usename, application_name, client_addr, state, xact_start, query];
    HighIOTables: HighIoTables, "High IO Tables", high_io_tables,
        [table, seq_scan, idx_scan, n_tup_ins, n_tup_upd, n_tup_del];
    CheckpointStats: CheckpointStats, "Checkpoint Stats", checkpoint_stats,
        [timed, requested, requested_pct, write_ms, sync_ms, avg_ms_per_checkpoint,
         buffers_written, restartpoints, since_reset];
    IoStats: IoStats, "I/O by Backend", io_stats,
        [backend_type, object, context, reads, read_ms, writes, write_ms, extends, hits,
         hit_pct, evictions, fsyncs];
    AutovacuumStats: AutoVacuumStats, "Autovacuum Stats", auto_vacuum_stats,
        [database_name, schema_name, table_name, pid, phase, heap_blks_total, heap_blks_scanned, heap_blks_vacuumed, index_vacuum_count, dead_item_ids, backend_start, backend_age];
    TableBloat: TableBloat, "Table Bloat", table_bloat,
        [schema, table, table_bytes, bloat_bytes, bloat_pct];
    ToastUsage: ToastStats, "Toast Usage", toast_stats,
        [schema_name, table_name, toast_schema, toast_table_name, toast_total_bytes, toast_table_bytes, toast_index_bytes, toast_live_tuples, toast_dead_tuples, last_autovacuum, last_vacuum, last_analyze, last_autoanalyze];
    TempFileUsage: TempFileUsage, "Temp File Usage", temp_file_usage,
        [datname, temp_files, temp_bytes, stats_reset];
    ConfigCheck: ConfigCheck, "Config Check", config_check,
        [name, current_value, unit, source, pending_restart, section, note, severity];
    SchemaBySize: SchemaBySize, "Schema by Size", schema_by_size,
        [schema_name, total_size, total_size_bytes];
    BlockingChains: BlockingChains, "Blocking Chains", blocking_chains,
        [waiting_pid, waiting_user, waiting_db, waiting_mode, waiting_for, blocking_pid,
         blocking_user, blocking_state, waiting_query, blocking_query];
    LargestTables: LargestTables, "Largest Tables", largest_tables,
        [schema, table, total_bytes, table_bytes, index_bytes, toast_bytes];
    LargestIndexes: LargestIndexes, "Largest Indexes", largest_indexes,
        [schema, index_name, index_bytes, on_relation];
    WraparoundRisk: WraparoundRisk, "Wraparound Risk", wraparound_risk,
        [kind, name, xid_age, pct_of_freeze_max, pct_of_wraparound, mxid_age,
         mxid_pct_of_freeze_max];
    ReplicationSlots: ReplicationSlots, "Replication Slots", replication_slots,
        [slot_name, slot_type, database, active, inactive_for, wal_status, retained_bytes,
         safe_wal_size, xmin_age, catalog_xmin_age];
    XminHorizon: XminHorizon, "Xmin Horizon Holders", xmin_horizon,
        [kind, holder, xmin_age, detail];
    PreparedXacts: PreparedXacts, "Prepared Transactions", prepared_xacts,
        [gid, xid_age, prepared_for, owner, database];
    WaitEvents: WaitEvents, "Wait Events", wait_events,
        [wait_event_type, wait_event, backends, example_pid, longest];
    ConnectionHeadroom: ConnectionHeadroom, "Connection Headroom", connection_headroom,
        [kind, name, connections, pct_of_limit];
    TopStatements: PgStatStatementsTop, "Top Statements", top_statements,
        [top_by, calls, total_ms, mean_ms, rows, shared_blks_read, temp_blks_written, query];
    ReplicationLag: ReplicationLag, "Replication Lag", replication_lag,
        [standby, client, state, sync_state, unsent_bytes, unflushed_bytes, unreplayed_bytes,
         write_lag, flush_lag, replay_lag, since_reply];
    WalArchiver: WalArchiver, "WAL Archiver", wal_archiver,
        [archive_mode, archived_count, failed_count, failing, last_archived_wal,
         since_archived, last_failed_wal, since_failed, ready_to_archive];
    DatabaseCounters: DatabaseCounters, "Database Counters", database_counters,
        [database, checksum_failures, deadlocks, conflicts, sessions_killed, sessions_fatal,
         rollback_pct, temp_files, temp_size, since_reset];
    MaintenanceProgress: MaintenanceProgress, "Maintenance Progress", maintenance_progress,
        [pid, command, target, phase, done, running_for];
    InvalidIndexes: InvalidIndexes, "Invalid Indexes", invalid_indexes,
        [index, on_table, size_bytes, size, maintained, building, definition];
    UnusedIndexes: UnusedIndexes, "Unused Indexes", unused_indexes,
        [index, on_table, size_bytes, size, stats_since_reset, definition];
    SequencesNearLimit: SequencesNearLimit, "Sequences Near Limit", sequences_near_limit,
        [sequence, feeds, limited_by, last_value, limit_value, pct_used];
    VacuumOverdue: VacuumOverdue, "Vacuum Overdue", vacuum_overdue,
        [table_name, autovacuum, dead_tuples, dead_threshold, inserted_since_vacuum,
         insert_threshold, since_autovacuum, since_vacuum];
    SettingsNotInEffect: SettingProblem, "Settings Not in Effect", settings_not_in_effect,
        [kind, name, current_value, detail];
}

#[cfg(test)]
mod tests {
    use super::{PredefinedQuery, field_metadata};

    #[test]
    fn every_entry_renders_its_rows_columns_in_order() {
        for query in PredefinedQuery::ALL {
            let columns: Vec<_> = field_metadata(*query).iter().map(|f| f.name).collect();
            assert_eq!(
                query.rendered_fields(),
                columns.as_slice(),
                "{}",
                query.name()
            );
        }
    }
}
