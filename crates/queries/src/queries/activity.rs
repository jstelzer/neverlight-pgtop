// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveConnections {
    pub datname: String,
    pub usename: String,
    pub client_addr: String,
    pub application_name: String,
    pub state: String,
    pub query_start: String,
    pub query: String,
}
pub struct ActiveConnectionsBorrowed<'a> {
    pub datname: &'a str,
    pub usename: &'a str,
    pub client_addr: &'a str,
    pub application_name: &'a str,
    pub state: &'a str,
    pub query_start: &'a str,
    pub query: &'a str,
}
impl<'a> From<ActiveConnectionsBorrowed<'a>> for ActiveConnections {
    fn from(
        ActiveConnectionsBorrowed {
            datname,
            usename,
            client_addr,
            application_name,
            state,
            query_start,
            query,
        }: ActiveConnectionsBorrowed<'a>,
    ) -> Self {
        Self {
            datname: datname.into(),
            usename: usename.into(),
            client_addr: client_addr.into(),
            application_name: application_name.into(),
            state: state.into(),
            query_start: query_start.into(),
            query: query.into(),
        }
    }
}
impl ActiveConnections {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "datname",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "usename",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "client_addr",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "application_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "state",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "query_start",
                rust_type: "String",
                pg_type: "pg_catalog.text",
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
pub struct IdleInTransaction {
    pub datname: String,
    pub pid: i32,
    pub usename: String,
    pub application_name: String,
    pub client_addr: String,
    pub state: String,
    pub xact_start: String,
    pub query: String,
}
pub struct IdleInTransactionBorrowed<'a> {
    pub datname: &'a str,
    pub pid: i32,
    pub usename: &'a str,
    pub application_name: &'a str,
    pub client_addr: &'a str,
    pub state: &'a str,
    pub xact_start: &'a str,
    pub query: &'a str,
}
impl<'a> From<IdleInTransactionBorrowed<'a>> for IdleInTransaction {
    fn from(
        IdleInTransactionBorrowed {
            datname,
            pid,
            usename,
            application_name,
            client_addr,
            state,
            xact_start,
            query,
        }: IdleInTransactionBorrowed<'a>,
    ) -> Self {
        Self {
            datname: datname.into(),
            pid,
            usename: usename.into(),
            application_name: application_name.into(),
            client_addr: client_addr.into(),
            state: state.into(),
            xact_start: xact_start.into(),
            query: query.into(),
        }
    }
}
impl IdleInTransaction {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "datname",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "usename",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "application_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "client_addr",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "state",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "xact_start",
                rust_type: "String",
                pg_type: "pg_catalog.text",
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
pub struct LongRunningTransactions {
    pub datname: String,
    pub pid: i32,
    pub usename: String,
    pub state: String,
    pub backend_xmin: String,
    pub xact_start: String,
}
pub struct LongRunningTransactionsBorrowed<'a> {
    pub datname: &'a str,
    pub pid: i32,
    pub usename: &'a str,
    pub state: &'a str,
    pub backend_xmin: &'a str,
    pub xact_start: &'a str,
}
impl<'a> From<LongRunningTransactionsBorrowed<'a>> for LongRunningTransactions {
    fn from(
        LongRunningTransactionsBorrowed {
            datname,
            pid,
            usename,
            state,
            backend_xmin,
            xact_start,
        }: LongRunningTransactionsBorrowed<'a>,
    ) -> Self {
        Self {
            datname: datname.into(),
            pid,
            usename: usename.into(),
            state: state.into(),
            backend_xmin: backend_xmin.into(),
            xact_start: xact_start.into(),
        }
    }
}
impl LongRunningTransactions {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "datname",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "usename",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "state",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "backend_xmin",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "xact_start",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SlowQueries {
    pub pid: i32,
    pub usename: String,
    pub datname: String,
    pub state: String,
    pub query_start: String,
    pub duration: String,
    pub query: String,
}
pub struct SlowQueriesBorrowed<'a> {
    pub pid: i32,
    pub usename: &'a str,
    pub datname: &'a str,
    pub state: &'a str,
    pub query_start: &'a str,
    pub duration: &'a str,
    pub query: &'a str,
}
impl<'a> From<SlowQueriesBorrowed<'a>> for SlowQueries {
    fn from(
        SlowQueriesBorrowed {
            pid,
            usename,
            datname,
            state,
            query_start,
            duration,
            query,
        }: SlowQueriesBorrowed<'a>,
    ) -> Self {
        Self {
            pid,
            usename: usename.into(),
            datname: datname.into(),
            state: state.into(),
            query_start: query_start.into(),
            duration: duration.into(),
            query: query.into(),
        }
    }
}
impl SlowQueries {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "usename",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "datname",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "state",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "query_start",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "duration",
                rust_type: "String",
                pg_type: "pg_catalog.text",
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
pub struct HighIoTables {
    pub table: String,
    pub seq_scan: i64,
    pub idx_scan: i64,
    pub n_tup_ins: i64,
    pub n_tup_upd: i64,
    pub n_tup_del: i64,
}
pub struct HighIoTablesBorrowed<'a> {
    pub table: &'a str,
    pub seq_scan: i64,
    pub idx_scan: i64,
    pub n_tup_ins: i64,
    pub n_tup_upd: i64,
    pub n_tup_del: i64,
}
impl<'a> From<HighIoTablesBorrowed<'a>> for HighIoTables {
    fn from(
        HighIoTablesBorrowed {
            table,
            seq_scan,
            idx_scan,
            n_tup_ins,
            n_tup_upd,
            n_tup_del,
        }: HighIoTablesBorrowed<'a>,
    ) -> Self {
        Self {
            table: table.into(),
            seq_scan,
            idx_scan,
            n_tup_ins,
            n_tup_upd,
            n_tup_del,
        }
    }
}
impl HighIoTables {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "table",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "seq_scan",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "idx_scan",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "n_tup_ins",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "n_tup_upd",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "n_tup_del",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct TempFileUsage {
    pub datname: String,
    pub pid: i32,
    pub usename: String,
    pub query: String,
    pub temp_files: i64,
    pub temp_bytes: i64,
}
pub struct TempFileUsageBorrowed<'a> {
    pub datname: &'a str,
    pub pid: i32,
    pub usename: &'a str,
    pub query: &'a str,
    pub temp_files: i64,
    pub temp_bytes: i64,
}
impl<'a> From<TempFileUsageBorrowed<'a>> for TempFileUsage {
    fn from(
        TempFileUsageBorrowed {
            datname,
            pid,
            usename,
            query,
            temp_files,
            temp_bytes,
        }: TempFileUsageBorrowed<'a>,
    ) -> Self {
        Self {
            datname: datname.into(),
            pid,
            usename: usename.into(),
            query: query.into(),
            temp_files,
            temp_bytes,
        }
    }
}
impl TempFileUsage {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "datname",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "usename",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "query",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "temp_files",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "temp_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct ActiveConnectionsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ActiveConnectionsBorrowed, tokio_postgres::Error>,
    mapper: fn(ActiveConnectionsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ActiveConnectionsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ActiveConnectionsBorrowed) -> R,
    ) -> ActiveConnectionsQuery<'c, 'a, 's, C, R, N> {
        ActiveConnectionsQuery {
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
pub struct IdleInTransactionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<IdleInTransactionBorrowed, tokio_postgres::Error>,
    mapper: fn(IdleInTransactionBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> IdleInTransactionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(IdleInTransactionBorrowed) -> R,
    ) -> IdleInTransactionQuery<'c, 'a, 's, C, R, N> {
        IdleInTransactionQuery {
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
pub struct LongRunningTransactionsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<LongRunningTransactionsBorrowed, tokio_postgres::Error>,
    mapper: fn(LongRunningTransactionsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> LongRunningTransactionsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(LongRunningTransactionsBorrowed) -> R,
    ) -> LongRunningTransactionsQuery<'c, 'a, 's, C, R, N> {
        LongRunningTransactionsQuery {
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
pub struct SlowQueriesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<SlowQueriesBorrowed, tokio_postgres::Error>,
    mapper: fn(SlowQueriesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SlowQueriesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SlowQueriesBorrowed) -> R,
    ) -> SlowQueriesQuery<'c, 'a, 's, C, R, N> {
        SlowQueriesQuery {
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
pub struct HighIoTablesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HighIoTablesBorrowed, tokio_postgres::Error>,
    mapper: fn(HighIoTablesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HighIoTablesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HighIoTablesBorrowed) -> R,
    ) -> HighIoTablesQuery<'c, 'a, 's, C, R, N> {
        HighIoTablesQuery {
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
pub struct TempFileUsageQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<TempFileUsageBorrowed, tokio_postgres::Error>,
    mapper: fn(TempFileUsageBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> TempFileUsageQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(TempFileUsageBorrowed) -> R,
    ) -> TempFileUsageQuery<'c, 'a, 's, C, R, N> {
        TempFileUsageQuery {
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
pub struct ActiveConnectionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn active_connections() -> ActiveConnectionsStmt {
    ActiveConnectionsStmt(
        "SELECT COALESCE(datname::text, '') AS datname, COALESCE(usename::text, '') AS usename, COALESCE(client_addr::text, '') AS client_addr, COALESCE(application_name::text, '') AS application_name, COALESCE(state::text, '')           AS state, COALESCE(query_start::text, '')     AS query_start, COALESCE(query::text, '')           AS query FROM pg_stat_activity ORDER BY query_start DESC NULLS LAST",
        None,
    )
}
impl ActiveConnectionsStmt {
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
    ) -> ActiveConnectionsQuery<'c, 'a, 's, C, ActiveConnections, 0> {
        ActiveConnectionsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ActiveConnectionsBorrowed, tokio_postgres::Error> {
                Ok(ActiveConnectionsBorrowed {
                    datname: row.try_get(0)?,
                    usename: row.try_get(1)?,
                    client_addr: row.try_get(2)?,
                    application_name: row.try_get(3)?,
                    state: row.try_get(4)?,
                    query_start: row.try_get(5)?,
                    query: row.try_get(6)?,
                })
            },
            mapper: |it| ActiveConnections::from(it),
        }
    }
}
pub struct IdleInTransactionStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn idle_in_transaction() -> IdleInTransactionStmt {
    IdleInTransactionStmt(
        "SELECT COALESCE(datname::text, '') AS datname, pid, COALESCE(usename::text, '') AS usename, COALESCE(application_name::text, '') AS application_name, COALESCE(client_addr::text, '') AS client_addr, COALESCE(state::text, '') AS state, COALESCE(xact_start::text, '') AS xact_start, COALESCE(query::text, '') AS query FROM pg_stat_activity WHERE state = 'idle in transaction' ORDER BY xact_start DESC",
        None,
    )
}
impl IdleInTransactionStmt {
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
    ) -> IdleInTransactionQuery<'c, 'a, 's, C, IdleInTransaction, 0> {
        IdleInTransactionQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<IdleInTransactionBorrowed, tokio_postgres::Error> {
                Ok(IdleInTransactionBorrowed {
                    datname: row.try_get(0)?,
                    pid: row.try_get(1)?,
                    usename: row.try_get(2)?,
                    application_name: row.try_get(3)?,
                    client_addr: row.try_get(4)?,
                    state: row.try_get(5)?,
                    xact_start: row.try_get(6)?,
                    query: row.try_get(7)?,
                })
            },
            mapper: |it| IdleInTransaction::from(it),
        }
    }
}
pub struct LongRunningTransactionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn long_running_transactions() -> LongRunningTransactionsStmt {
    LongRunningTransactionsStmt(
        "SELECT COALESCE(datname::text, '') AS datname, pid, COALESCE(usename::text, '') AS usename, COALESCE(state::text, '') AS state, backend_xmin::text, COALESCE(xact_start::text, '') AS xact_start FROM pg_stat_activity WHERE backend_xmin IS NOT NULL ORDER BY age(backend_xmin) DESC",
        None,
    )
}
impl LongRunningTransactionsStmt {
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
    ) -> LongRunningTransactionsQuery<'c, 'a, 's, C, LongRunningTransactions, 0> {
        LongRunningTransactionsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<LongRunningTransactionsBorrowed, tokio_postgres::Error> {
                Ok(LongRunningTransactionsBorrowed {
                    datname: row.try_get(0)?,
                    pid: row.try_get(1)?,
                    usename: row.try_get(2)?,
                    state: row.try_get(3)?,
                    backend_xmin: row.try_get(4)?,
                    xact_start: row.try_get(5)?,
                })
            },
            mapper: |it| LongRunningTransactions::from(it),
        }
    }
}
pub struct SlowQueriesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn slow_queries() -> SlowQueriesStmt {
    SlowQueriesStmt(
        "SELECT pid, COALESCE(usename::text, '') AS usename, COALESCE(datname::text, '') AS datname, COALESCE(state::text, '') AS state, COALESCE(query_start::text, '') AS query_start, COALESCE((now() - query_start)::text, '') AS duration, COALESCE(query::text, '') AS query FROM pg_stat_activity WHERE state = 'active' ORDER BY now() - query_start DESC NULLS LAST LIMIT 10",
        None,
    )
}
impl SlowQueriesStmt {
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
    ) -> SlowQueriesQuery<'c, 'a, 's, C, SlowQueries, 0> {
        SlowQueriesQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<SlowQueriesBorrowed, tokio_postgres::Error> {
                    Ok(SlowQueriesBorrowed {
                        pid: row.try_get(0)?,
                        usename: row.try_get(1)?,
                        datname: row.try_get(2)?,
                        state: row.try_get(3)?,
                        query_start: row.try_get(4)?,
                        duration: row.try_get(5)?,
                        query: row.try_get(6)?,
                    })
                },
            mapper: |it| SlowQueries::from(it),
        }
    }
}
pub struct HighIoTablesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn high_io_tables() -> HighIoTablesStmt {
    HighIoTablesStmt(
        "SELECT relname::text AS table, COALESCE(seq_scan, 0) AS seq_scan, COALESCE(idx_scan, 0) AS idx_scan, COALESCE(n_tup_ins, 0) AS n_tup_ins, COALESCE(n_tup_upd, 0) AS n_tup_upd, COALESCE(n_tup_del, 0) AS n_tup_del FROM pg_stat_user_tables ORDER BY seq_scan DESC LIMIT 10",
        None,
    )
}
impl HighIoTablesStmt {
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
    ) -> HighIoTablesQuery<'c, 'a, 's, C, HighIoTables, 0> {
        HighIoTablesQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HighIoTablesBorrowed, tokio_postgres::Error> {
                    Ok(HighIoTablesBorrowed {
                        table: row.try_get(0)?,
                        seq_scan: row.try_get(1)?,
                        idx_scan: row.try_get(2)?,
                        n_tup_ins: row.try_get(3)?,
                        n_tup_upd: row.try_get(4)?,
                        n_tup_del: row.try_get(5)?,
                    })
                },
            mapper: |it| HighIoTables::from(it),
        }
    }
}
pub struct TempFileUsageStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn temp_file_usage() -> TempFileUsageStmt {
    TempFileUsageStmt(
        "SELECT COALESCE(pg_stat_database.datname::text, '') AS datname, pid, COALESCE(usename::text, '') AS usename, COALESCE(query::text, '') AS query, temp_files, temp_bytes FROM pg_stat_activity JOIN pg_stat_database ON pg_stat_activity.datid = pg_stat_database.datid WHERE temp_files > 0 OR temp_bytes > 0 ORDER BY temp_bytes DESC LIMIT 10",
        None,
    )
}
impl TempFileUsageStmt {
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
    ) -> TempFileUsageQuery<'c, 'a, 's, C, TempFileUsage, 0> {
        TempFileUsageQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<TempFileUsageBorrowed, tokio_postgres::Error> {
                    Ok(TempFileUsageBorrowed {
                        datname: row.try_get(0)?,
                        pid: row.try_get(1)?,
                        usename: row.try_get(2)?,
                        query: row.try_get(3)?,
                        temp_files: row.try_get(4)?,
                        temp_bytes: row.try_get(5)?,
                    })
                },
            mapper: |it| TempFileUsage::from(it),
        }
    }
}
