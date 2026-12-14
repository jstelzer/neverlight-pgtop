// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct TopBarInfo {
    pub pg_version: String,
    pub cache_hit_ratio: rust_decimal::Decimal,
    pub active_connections: i32,
    pub db_size_mb: rust_decimal::Decimal,
    pub total_sessions: i64,
    pub total_deadlocks: i64,
    pub total_transactions: i64,
    pub total_tuples_returned: i64,
    pub stats_reset_epoch: rust_decimal::Decimal,
    pub current_epoch: rust_decimal::Decimal,
    pub replication_lag_seconds: Option<i32>,
    pub ssl: bool,
}
pub struct TopBarInfoBorrowed<'a> {
    pub pg_version: &'a str,
    pub cache_hit_ratio: rust_decimal::Decimal,
    pub active_connections: i32,
    pub db_size_mb: rust_decimal::Decimal,
    pub total_sessions: i64,
    pub total_deadlocks: i64,
    pub total_transactions: i64,
    pub total_tuples_returned: i64,
    pub stats_reset_epoch: rust_decimal::Decimal,
    pub current_epoch: rust_decimal::Decimal,
    pub replication_lag_seconds: Option<i32>,
    pub ssl: bool,
}
impl<'a> From<TopBarInfoBorrowed<'a>> for TopBarInfo {
    fn from(
        TopBarInfoBorrowed {
            pg_version,
            cache_hit_ratio,
            active_connections,
            db_size_mb,
            total_sessions,
            total_deadlocks,
            total_transactions,
            total_tuples_returned,
            stats_reset_epoch,
            current_epoch,
            replication_lag_seconds,
            ssl,
        }: TopBarInfoBorrowed<'a>,
    ) -> Self {
        Self {
            pg_version: pg_version.into(),
            cache_hit_ratio,
            active_connections,
            db_size_mb,
            total_sessions,
            total_deadlocks,
            total_transactions,
            total_tuples_returned,
            stats_reset_epoch,
            current_epoch,
            replication_lag_seconds,
            ssl,
        }
    }
}
impl TopBarInfo {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "pg_version",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "cache_hit_ratio",
                rust_type: "rust_decimal::Decimal",
                pg_type: "pg_catalog.numeric",
            },
            FieldMetadata {
                name: "active_connections",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "db_size_mb",
                rust_type: "rust_decimal::Decimal",
                pg_type: "pg_catalog.numeric",
            },
            FieldMetadata {
                name: "total_sessions",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "total_deadlocks",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "total_transactions",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "total_tuples_returned",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "stats_reset_epoch",
                rust_type: "rust_decimal::Decimal",
                pg_type: "pg_catalog.numeric",
            },
            FieldMetadata {
                name: "current_epoch",
                rust_type: "rust_decimal::Decimal",
                pg_type: "pg_catalog.numeric",
            },
            FieldMetadata {
                name: "replication_lag_seconds",
                rust_type: "Option<i32>",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "ssl",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct TopBarInfoQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<TopBarInfoBorrowed, tokio_postgres::Error>,
    mapper: fn(TopBarInfoBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> TopBarInfoQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(TopBarInfoBorrowed) -> R,
    ) -> TopBarInfoQuery<'c, 'a, 's, C, R, N> {
        TopBarInfoQuery {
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
pub struct BoolQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<bool, tokio_postgres::Error>,
    mapper: fn(bool) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> BoolQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(bool) -> R) -> BoolQuery<'c, 'a, 's, C, R, N> {
        BoolQuery {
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
pub struct RustdecimalDecimalQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<rust_decimal::Decimal, tokio_postgres::Error>,
    mapper: fn(rust_decimal::Decimal) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> RustdecimalDecimalQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(rust_decimal::Decimal) -> R,
    ) -> RustdecimalDecimalQuery<'c, 'a, 's, C, R, N> {
        RustdecimalDecimalQuery {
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
pub struct TopBarInfoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn top_bar_info() -> TopBarInfoStmt {
    TopBarInfoStmt(
        "SELECT CASE WHEN position(' on ' in version()) > 0 THEN substring(version() from 1 for position(' on ' in version()) - 1) ELSE version() END as pg_version, ROUND( CASE WHEN (blks_hit + blks_read) > 0 THEN (blks_hit * 100.0 / (blks_hit + blks_read)) ELSE 100.0 END, 1 ) as cache_hit_ratio, numbackends as active_connections, ROUND(pg_database_size(current_database()) / 1024.0 / 1024.0, 1) as db_size_mb, sessions as total_sessions, deadlocks as total_deadlocks, xact_commit + xact_rollback as total_transactions, tup_returned as total_tuples_returned, COALESCE(EXTRACT(EPOCH FROM stats_reset), 0) as stats_reset_epoch, EXTRACT(EPOCH FROM now()) as current_epoch, CASE WHEN pg_is_in_recovery() THEN EXTRACT(EPOCH FROM now() - pg_last_xact_replay_timestamp())::int ELSE NULL END as replication_lag_seconds, COALESCE((SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()), false) as ssl FROM pg_stat_database WHERE datname = current_database()",
        None,
    )
}
impl TopBarInfoStmt {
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
    ) -> TopBarInfoQuery<'c, 'a, 's, C, TopBarInfo, 0> {
        TopBarInfoQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<TopBarInfoBorrowed, tokio_postgres::Error> {
                    Ok(TopBarInfoBorrowed {
                        pg_version: row.try_get(0)?,
                        cache_hit_ratio: row.try_get(1)?,
                        active_connections: row.try_get(2)?,
                        db_size_mb: row.try_get(3)?,
                        total_sessions: row.try_get(4)?,
                        total_deadlocks: row.try_get(5)?,
                        total_transactions: row.try_get(6)?,
                        total_tuples_returned: row.try_get(7)?,
                        stats_reset_epoch: row.try_get(8)?,
                        current_epoch: row.try_get(9)?,
                        replication_lag_seconds: row.try_get(10)?,
                        ssl: row.try_get(11)?,
                    })
                },
            mapper: |it| TopBarInfo::from(it),
        }
    }
}
pub struct ServerKindStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn server_kind() -> ServerKindStmt {
    ServerKindStmt(
        "SELECT to_regproc('aurora_version') IS NOT NULL AS aurora",
        None,
    )
}
impl ServerKindStmt {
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
    ) -> BoolQuery<'c, 'a, 's, C, bool, 0> {
        BoolQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct WalWrittenStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn wal_written() -> WalWrittenStmt {
    WalWrittenStmt("SELECT wal_bytes FROM pg_stat_wal", None)
}
impl WalWrittenStmt {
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
    ) -> RustdecimalDecimalQuery<'c, 'a, 's, C, rust_decimal::Decimal, 0> {
        RustdecimalDecimalQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct SessionsVisibleStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn sessions_visible() -> SessionsVisibleStmt {
    SessionsVisibleStmt(
        "SELECT pg_has_role('pg_read_all_stats', 'USAGE') AS read_all_stats",
        None,
    )
}
impl SessionsVisibleStmt {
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
    ) -> BoolQuery<'c, 'a, 's, C, bool, 0> {
        BoolQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
