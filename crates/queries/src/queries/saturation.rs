// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionHeadroom {
    pub kind: String,
    pub name: String,
    pub connections: i64,
    pub pct_of_limit: f64,
}
pub struct ConnectionHeadroomBorrowed<'a> {
    pub kind: &'a str,
    pub name: &'a str,
    pub connections: i64,
    pub pct_of_limit: f64,
}
impl<'a> From<ConnectionHeadroomBorrowed<'a>> for ConnectionHeadroom {
    fn from(
        ConnectionHeadroomBorrowed {
            kind,
            name,
            connections,
            pct_of_limit,
        }: ConnectionHeadroomBorrowed<'a>,
    ) -> Self {
        Self {
            kind: kind.into(),
            name: name.into(),
            connections,
            pct_of_limit,
        }
    }
}
impl ConnectionHeadroom {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "kind",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "connections",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "pct_of_limit",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct PgStatStatementsStatus {
    pub installed: bool,
    pub loaded: bool,
}
impl PgStatStatementsStatus {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "installed",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "loaded",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct PgStatStatementsTop {
    pub top_by: String,
    pub calls: i64,
    pub total_ms: f64,
    pub mean_ms: f64,
    pub rows: i64,
    pub shared_blks_read: i64,
    pub temp_blks_written: i64,
    pub query: String,
}
pub struct PgStatStatementsTopBorrowed<'a> {
    pub top_by: &'a str,
    pub calls: i64,
    pub total_ms: f64,
    pub mean_ms: f64,
    pub rows: i64,
    pub shared_blks_read: i64,
    pub temp_blks_written: i64,
    pub query: &'a str,
}
impl<'a> From<PgStatStatementsTopBorrowed<'a>> for PgStatStatementsTop {
    fn from(
        PgStatStatementsTopBorrowed {
            top_by,
            calls,
            total_ms,
            mean_ms,
            rows,
            shared_blks_read,
            temp_blks_written,
            query,
        }: PgStatStatementsTopBorrowed<'a>,
    ) -> Self {
        Self {
            top_by: top_by.into(),
            calls,
            total_ms,
            mean_ms,
            rows,
            shared_blks_read,
            temp_blks_written,
            query: query.into(),
        }
    }
}
impl PgStatStatementsTop {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "top_by",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "calls",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "total_ms",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "mean_ms",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "rows",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "shared_blks_read",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "temp_blks_written",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "query",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ReplicationLag {
    pub standby: String,
    pub client: String,
    pub state: String,
    pub sync_state: String,
    pub unsent_bytes: i64,
    pub unflushed_bytes: i64,
    pub unreplayed_bytes: i64,
    pub write_lag: String,
    pub flush_lag: String,
    pub replay_lag: String,
    pub since_reply: String,
}
pub struct ReplicationLagBorrowed<'a> {
    pub standby: &'a str,
    pub client: &'a str,
    pub state: &'a str,
    pub sync_state: &'a str,
    pub unsent_bytes: i64,
    pub unflushed_bytes: i64,
    pub unreplayed_bytes: i64,
    pub write_lag: &'a str,
    pub flush_lag: &'a str,
    pub replay_lag: &'a str,
    pub since_reply: &'a str,
}
impl<'a> From<ReplicationLagBorrowed<'a>> for ReplicationLag {
    fn from(
        ReplicationLagBorrowed {
            standby,
            client,
            state,
            sync_state,
            unsent_bytes,
            unflushed_bytes,
            unreplayed_bytes,
            write_lag,
            flush_lag,
            replay_lag,
            since_reply,
        }: ReplicationLagBorrowed<'a>,
    ) -> Self {
        Self {
            standby: standby.into(),
            client: client.into(),
            state: state.into(),
            sync_state: sync_state.into(),
            unsent_bytes,
            unflushed_bytes,
            unreplayed_bytes,
            write_lag: write_lag.into(),
            flush_lag: flush_lag.into(),
            replay_lag: replay_lag.into(),
            since_reply: since_reply.into(),
        }
    }
}
impl ReplicationLag {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "standby",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "client",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "state",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "sync_state",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "unsent_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "unflushed_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "unreplayed_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "write_lag",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "flush_lag",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "replay_lag",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "since_reply",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct WalArchiver {
    pub archive_mode: String,
    pub archived_count: i64,
    pub failed_count: i64,
    pub failing: bool,
    pub last_archived_wal: String,
    pub since_archived: String,
    pub last_failed_wal: String,
    pub since_failed: String,
    pub ready_to_archive: i64,
}
pub struct WalArchiverBorrowed<'a> {
    pub archive_mode: &'a str,
    pub archived_count: i64,
    pub failed_count: i64,
    pub failing: bool,
    pub last_archived_wal: &'a str,
    pub since_archived: &'a str,
    pub last_failed_wal: &'a str,
    pub since_failed: &'a str,
    pub ready_to_archive: i64,
}
impl<'a> From<WalArchiverBorrowed<'a>> for WalArchiver {
    fn from(
        WalArchiverBorrowed {
            archive_mode,
            archived_count,
            failed_count,
            failing,
            last_archived_wal,
            since_archived,
            last_failed_wal,
            since_failed,
            ready_to_archive,
        }: WalArchiverBorrowed<'a>,
    ) -> Self {
        Self {
            archive_mode: archive_mode.into(),
            archived_count,
            failed_count,
            failing,
            last_archived_wal: last_archived_wal.into(),
            since_archived: since_archived.into(),
            last_failed_wal: last_failed_wal.into(),
            since_failed: since_failed.into(),
            ready_to_archive,
        }
    }
}
impl WalArchiver {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "archive_mode",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "archived_count",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "failed_count",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "failing",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "last_archived_wal",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "since_archived",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "last_failed_wal",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "since_failed",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "ready_to_archive",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DatabaseCounters {
    pub database: String,
    pub checksum_failures: i64,
    pub deadlocks: i64,
    pub conflicts: i64,
    pub sessions_killed: i64,
    pub sessions_fatal: i64,
    pub rollback_pct: f64,
    pub temp_files: i64,
    pub temp_size: String,
    pub since_reset: String,
}
pub struct DatabaseCountersBorrowed<'a> {
    pub database: &'a str,
    pub checksum_failures: i64,
    pub deadlocks: i64,
    pub conflicts: i64,
    pub sessions_killed: i64,
    pub sessions_fatal: i64,
    pub rollback_pct: f64,
    pub temp_files: i64,
    pub temp_size: &'a str,
    pub since_reset: &'a str,
}
impl<'a> From<DatabaseCountersBorrowed<'a>> for DatabaseCounters {
    fn from(
        DatabaseCountersBorrowed {
            database,
            checksum_failures,
            deadlocks,
            conflicts,
            sessions_killed,
            sessions_fatal,
            rollback_pct,
            temp_files,
            temp_size,
            since_reset,
        }: DatabaseCountersBorrowed<'a>,
    ) -> Self {
        Self {
            database: database.into(),
            checksum_failures,
            deadlocks,
            conflicts,
            sessions_killed,
            sessions_fatal,
            rollback_pct,
            temp_files,
            temp_size: temp_size.into(),
            since_reset: since_reset.into(),
        }
    }
}
impl DatabaseCounters {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "database",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "checksum_failures",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "deadlocks",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "conflicts",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "sessions_killed",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "sessions_fatal",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "rollback_pct",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "temp_files",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "temp_size",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "since_reset",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct MaintenanceProgress {
    pub pid: i32,
    pub command: String,
    pub target: String,
    pub phase: String,
    pub done: String,
    pub running_for: String,
}
pub struct MaintenanceProgressBorrowed<'a> {
    pub pid: i32,
    pub command: &'a str,
    pub target: &'a str,
    pub phase: &'a str,
    pub done: &'a str,
    pub running_for: &'a str,
}
impl<'a> From<MaintenanceProgressBorrowed<'a>> for MaintenanceProgress {
    fn from(
        MaintenanceProgressBorrowed {
            pid,
            command,
            target,
            phase,
            done,
            running_for,
        }: MaintenanceProgressBorrowed<'a>,
    ) -> Self {
        Self {
            pid,
            command: command.into(),
            target: target.into(),
            phase: phase.into(),
            done: done.into(),
            running_for: running_for.into(),
        }
    }
}
impl MaintenanceProgress {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "command",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "target",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "phase",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "done",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "running_for",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct ConnectionHeadroomQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<ConnectionHeadroomBorrowed, tokio_postgres::Error>,
    mapper: fn(ConnectionHeadroomBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ConnectionHeadroomQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ConnectionHeadroomBorrowed) -> R,
    ) -> ConnectionHeadroomQuery<'c, 'a, 's, C, R, N> {
        ConnectionHeadroomQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct PgStatStatementsStatusQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<PgStatStatementsStatus, tokio_postgres::Error>,
    mapper: fn(PgStatStatementsStatus) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> PgStatStatementsStatusQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(PgStatStatementsStatus) -> R,
    ) -> PgStatStatementsStatusQuery<'c, 'a, 's, C, R, N> {
        PgStatStatementsStatusQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct PgStatStatementsTopQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<PgStatStatementsTopBorrowed, tokio_postgres::Error>,
    mapper: fn(PgStatStatementsTopBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> PgStatStatementsTopQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(PgStatStatementsTopBorrowed) -> R,
    ) -> PgStatStatementsTopQuery<'c, 'a, 's, C, R, N> {
        PgStatStatementsTopQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct ReplicationLagQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ReplicationLagBorrowed, tokio_postgres::Error>,
    mapper: fn(ReplicationLagBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ReplicationLagQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ReplicationLagBorrowed) -> R,
    ) -> ReplicationLagQuery<'c, 'a, 's, C, R, N> {
        ReplicationLagQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct WalArchiverQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<WalArchiverBorrowed, tokio_postgres::Error>,
    mapper: fn(WalArchiverBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> WalArchiverQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(WalArchiverBorrowed) -> R,
    ) -> WalArchiverQuery<'c, 'a, 's, C, R, N> {
        WalArchiverQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct DatabaseCountersQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<DatabaseCountersBorrowed, tokio_postgres::Error>,
    mapper: fn(DatabaseCountersBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> DatabaseCountersQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(DatabaseCountersBorrowed) -> R,
    ) -> DatabaseCountersQuery<'c, 'a, 's, C, R, N> {
        DatabaseCountersQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct MaintenanceProgressQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<MaintenanceProgressBorrowed, tokio_postgres::Error>,
    mapper: fn(MaintenanceProgressBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> MaintenanceProgressQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(MaintenanceProgressBorrowed) -> R,
    ) -> MaintenanceProgressQuery<'c, 'a, 's, C, R, N> {
        MaintenanceProgressQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct ConnectionHeadroomStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn connection_headroom() -> ConnectionHeadroomStmt {
    ConnectionHeadroomStmt(
        "WITH lim AS ( SELECT current_setting('max_connections')::int - current_setting('superuser_reserved_connections')::int - current_setting('reserved_connections')::int AS usable ), c AS ( SELECT * FROM pg_stat_activity WHERE backend_type = 'client backend' ), counted AS ( SELECT 1 AS ord, 'limit' AS kind, 'max_connections - reserved' AS name, (SELECT usable FROM lim)::bigint AS connections UNION ALL SELECT 2, 'headroom', 'free', (SELECT usable FROM lim) - (SELECT count(*) FROM c) UNION ALL SELECT 3, 'state', COALESCE(state, 'unknown'), count(*) FROM c GROUP BY 3 UNION ALL (SELECT 4, 'user', COALESCE(usename::text, ''), count(*) FROM c GROUP BY 3 ORDER BY 4 DESC, 3 LIMIT 5) UNION ALL (SELECT 5, 'application', COALESCE(NULLIF(application_name, ''), '(none)'), count(*) FROM c GROUP BY 3 ORDER BY 4 DESC, 3 LIMIT 5) UNION ALL (SELECT 6, 'client', COALESCE(host(client_addr), 'local socket'), count(*) FROM c GROUP BY 3 ORDER BY 4 DESC, 3 LIMIT 5) ) SELECT kind, name, connections, COALESCE(round(100.0 * connections / NULLIF((SELECT usable FROM lim), 0), 1), 0)::float8 AS pct_of_limit FROM counted ORDER BY ord, connections DESC, name",
        None,
    )
}
impl ConnectionHeadroomStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> ConnectionHeadroomQuery<'c, 'a, 's, C, ConnectionHeadroom, 0> {
        ConnectionHeadroomQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ConnectionHeadroomBorrowed, tokio_postgres::Error> {
                Ok(ConnectionHeadroomBorrowed {
                    kind: row.try_get(0)?,
                    name: row.try_get(1)?,
                    connections: row.try_get(2)?,
                    pct_of_limit: row.try_get(3)?,
                })
            },
            mapper: |it| ConnectionHeadroom::from(it),
        }
    }
}
pub struct PgStatStatementsStatusStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn pg_stat_statements_status() -> PgStatStatementsStatusStmt {
    PgStatStatementsStatusStmt(
        "SELECT EXISTS (SELECT 1 FROM pg_extension WHERE extname = 'pg_stat_statements') AS installed, COALESCE((SELECT setting ~ '(^|[\\s,\"])pg_stat_statements([\\s,\"]|$)' FROM pg_settings WHERE name = 'shared_preload_libraries'), true) AS loaded",
        None,
    )
}
impl PgStatStatementsStatusStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> PgStatStatementsStatusQuery<'c, 'a, 's, C, PgStatStatementsStatus, 0> {
        PgStatStatementsStatusQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<PgStatStatementsStatus, tokio_postgres::Error> {
                Ok(PgStatStatementsStatus {
                    installed: row.try_get(0)?,
                    loaded: row.try_get(1)?,
                })
            },
            mapper: |it| PgStatStatementsStatus::from(it),
        }
    }
}
pub struct PgStatStatementsTopStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn pg_stat_statements_top() -> PgStatStatementsTopStmt {
    PgStatStatementsTopStmt(
        "WITH s AS ( SELECT calls, total_exec_time, mean_exec_time, rows, shared_blks_read, temp_blks_written, query, row_number() OVER (ORDER BY total_exec_time DESC) AS r_total, row_number() OVER (ORDER BY mean_exec_time DESC) AS r_mean, row_number() OVER (ORDER BY calls DESC) AS r_calls, row_number() OVER (ORDER BY shared_blks_read DESC) AS r_read, row_number() OVER (ORDER BY temp_blks_written DESC) AS r_temp FROM pg_stat_statements ) SELECT concat_ws(' ', CASE WHEN r_total <= 5 THEN 'total' END, CASE WHEN r_mean <= 5 THEN 'mean' END, CASE WHEN r_calls <= 5 THEN 'calls' END, CASE WHEN r_read <= 5 AND shared_blks_read > 0 THEN 'read' END, CASE WHEN r_temp <= 5 AND temp_blks_written > 0 THEN 'temp' END) AS top_by, calls, round(total_exec_time::numeric, 1)::float8 AS total_ms, round(mean_exec_time::numeric, 2)::float8 AS mean_ms, rows, shared_blks_read, temp_blks_written, COALESCE(left(regexp_replace(query, '\\s+', ' ', 'g'), 200), '') AS query FROM s WHERE r_total <= 5 OR r_mean <= 5 OR r_calls <= 5 OR (r_read <= 5 AND shared_blks_read > 0) OR (r_temp <= 5 AND temp_blks_written > 0) ORDER BY total_exec_time DESC LIMIT 25",
        None,
    )
}
impl PgStatStatementsTopStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> PgStatStatementsTopQuery<'c, 'a, 's, C, PgStatStatementsTop, 0> {
        PgStatStatementsTopQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<PgStatStatementsTopBorrowed, tokio_postgres::Error> {
                Ok(PgStatStatementsTopBorrowed {
                    top_by: row.try_get(0)?,
                    calls: row.try_get(1)?,
                    total_ms: row.try_get(2)?,
                    mean_ms: row.try_get(3)?,
                    rows: row.try_get(4)?,
                    shared_blks_read: row.try_get(5)?,
                    temp_blks_written: row.try_get(6)?,
                    query: row.try_get(7)?,
                })
            },
            mapper: |it| PgStatStatementsTop::from(it),
        }
    }
}
pub struct ReplicationLagStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn replication_lag() -> ReplicationLagStmt {
    ReplicationLagStmt(
        "WITH cur AS ( SELECT CASE WHEN pg_is_in_recovery() THEN pg_last_wal_receive_lsn() ELSE pg_current_wal_lsn() END AS lsn ) SELECT COALESCE(NULLIF(r.application_name, ''), '(none)') AS standby, COALESCE(host(r.client_addr), 'local socket') AS client, COALESCE(r.state, '') AS state, COALESCE(r.sync_state, '') AS sync_state, COALESCE(pg_wal_lsn_diff(cur.lsn, r.sent_lsn), 0)::bigint AS unsent_bytes, COALESCE(pg_wal_lsn_diff(cur.lsn, r.flush_lsn), 0)::bigint AS unflushed_bytes, COALESCE(pg_wal_lsn_diff(cur.lsn, r.replay_lsn), 0)::bigint AS unreplayed_bytes, COALESCE(r.write_lag::text, '') AS write_lag, COALESCE(r.flush_lag::text, '') AS flush_lag, COALESCE(r.replay_lag::text, '') AS replay_lag, COALESCE((now() - r.reply_time)::text, '') AS since_reply FROM pg_stat_replication r, cur ORDER BY unreplayed_bytes DESC LIMIT 50",
        None,
    )
}
impl ReplicationLagStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> ReplicationLagQuery<'c, 'a, 's, C, ReplicationLag, 0> {
        ReplicationLagQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ReplicationLagBorrowed, tokio_postgres::Error> {
                Ok(ReplicationLagBorrowed {
                    standby: row.try_get(0)?,
                    client: row.try_get(1)?,
                    state: row.try_get(2)?,
                    sync_state: row.try_get(3)?,
                    unsent_bytes: row.try_get(4)?,
                    unflushed_bytes: row.try_get(5)?,
                    unreplayed_bytes: row.try_get(6)?,
                    write_lag: row.try_get(7)?,
                    flush_lag: row.try_get(8)?,
                    replay_lag: row.try_get(9)?,
                    since_reply: row.try_get(10)?,
                })
            },
            mapper: |it| ReplicationLag::from(it),
        }
    }
}
pub struct WalArchiverStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn wal_archiver() -> WalArchiverStmt {
    WalArchiverStmt(
        "SELECT current_setting('archive_mode') AS archive_mode, archived_count, failed_count, (last_failed_time IS NOT NULL AND (last_archived_time IS NULL OR last_failed_time > last_archived_time)) AS failing, COALESCE(last_archived_wal, '') AS last_archived_wal, COALESCE((now() - last_archived_time)::text, 'never') AS since_archived, COALESCE(last_failed_wal, '') AS last_failed_wal, COALESCE((now() - last_failed_time)::text, 'never') AS since_failed, CASE WHEN has_function_privilege('pg_ls_archive_statusdir()', 'execute') THEN (SELECT count(*) FROM pg_ls_archive_statusdir() WHERE name LIKE '%.ready') ELSE -1 END::bigint AS ready_to_archive FROM pg_stat_archiver",
        None,
    )
}
impl WalArchiverStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> WalArchiverQuery<'c, 'a, 's, C, WalArchiver, 0> {
        WalArchiverQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<WalArchiverBorrowed, tokio_postgres::Error> {
                    Ok(WalArchiverBorrowed {
                        archive_mode: row.try_get(0)?,
                        archived_count: row.try_get(1)?,
                        failed_count: row.try_get(2)?,
                        failing: row.try_get(3)?,
                        last_archived_wal: row.try_get(4)?,
                        since_archived: row.try_get(5)?,
                        last_failed_wal: row.try_get(6)?,
                        since_failed: row.try_get(7)?,
                        ready_to_archive: row.try_get(8)?,
                    })
                },
            mapper: |it| WalArchiver::from(it),
        }
    }
}
pub struct DatabaseCountersStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn database_counters() -> DatabaseCountersStmt {
    DatabaseCountersStmt(
        "SELECT COALESCE(datname::text, '(shared objects)') AS database, COALESCE(checksum_failures, 0) AS checksum_failures, deadlocks, conflicts, sessions_killed, sessions_fatal, COALESCE(round(100.0 * xact_rollback / NULLIF(xact_commit + xact_rollback, 0), 2), 0)::float8 AS rollback_pct, temp_files, pg_size_pretty(temp_bytes) AS temp_size, COALESCE((now() - stats_reset)::text, 'never') AS since_reset FROM pg_stat_database WHERE datname IS NOT NULL OR COALESCE(checksum_failures, 0) > 0 ORDER BY 2 DESC, deadlocks DESC, conflicts DESC, rollback_pct DESC, database LIMIT 50",
        None,
    )
}
impl DatabaseCountersStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> DatabaseCountersQuery<'c, 'a, 's, C, DatabaseCounters, 0> {
        DatabaseCountersQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<DatabaseCountersBorrowed, tokio_postgres::Error> {
                Ok(DatabaseCountersBorrowed {
                    database: row.try_get(0)?,
                    checksum_failures: row.try_get(1)?,
                    deadlocks: row.try_get(2)?,
                    conflicts: row.try_get(3)?,
                    sessions_killed: row.try_get(4)?,
                    sessions_fatal: row.try_get(5)?,
                    rollback_pct: row.try_get(6)?,
                    temp_files: row.try_get(7)?,
                    temp_size: row.try_get(8)?,
                    since_reset: row.try_get(9)?,
                })
            },
            mapper: |it| DatabaseCounters::from(it),
        }
    }
}
pub struct MaintenanceProgressStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn maintenance_progress() -> MaintenanceProgressStmt {
    MaintenanceProgressStmt(
        "WITH p AS ( SELECT pid, datid, relid, 'VACUUM' AS command, phase, heap_blks_scanned::float8 AS done, heap_blks_total::float8 AS total FROM pg_stat_progress_vacuum UNION ALL SELECT pid, datid, relid, 'ANALYZE', phase, sample_blks_scanned, sample_blks_total FROM pg_stat_progress_analyze UNION ALL SELECT pid, datid, relid, command, phase, CASE WHEN blocks_total > 0 THEN blocks_done ELSE tuples_done END, CASE WHEN blocks_total > 0 THEN blocks_total ELSE tuples_total END FROM pg_stat_progress_create_index UNION ALL SELECT pid, datid, relid, command, phase, heap_blks_scanned, heap_blks_total FROM pg_stat_progress_cluster UNION ALL SELECT pid, NULL::oid, NULL::oid, 'BASE BACKUP', phase, backup_streamed, backup_total FROM pg_stat_progress_basebackup UNION ALL SELECT pid, datid, relid, command, type, bytes_processed, bytes_total FROM pg_stat_progress_copy ) SELECT p.pid, p.command, CASE WHEN p.relid IS NULL OR p.relid = 0 THEN '' WHEN p.datid = (SELECT oid FROM pg_database WHERE datname = current_database()) THEN p.relid::regclass::text ELSE concat(d.datname, ' oid ', p.relid) END AS target, COALESCE(p.phase, '') AS phase, COALESCE(round((100 * p.done / NULLIF(p.total, 0))::numeric, 1)::text || '%', '') AS done, COALESCE((now() - a.query_start)::text, '') AS running_for FROM p LEFT JOIN pg_database d ON d.oid = p.datid LEFT JOIN pg_stat_activity a ON a.pid = p.pid ORDER BY a.query_start NULLS LAST, p.pid LIMIT 50",
        None,
    )
}
impl MaintenanceProgressStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> MaintenanceProgressQuery<'c, 'a, 's, C, MaintenanceProgress, 0> {
        MaintenanceProgressQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<MaintenanceProgressBorrowed, tokio_postgres::Error> {
                Ok(MaintenanceProgressBorrowed {
                    pid: row.try_get(0)?,
                    command: row.try_get(1)?,
                    target: row.try_get(2)?,
                    phase: row.try_get(3)?,
                    done: row.try_get(4)?,
                    running_for: row.try_get(5)?,
                })
            },
            mapper: |it| MaintenanceProgress::from(it),
        }
    }
}
