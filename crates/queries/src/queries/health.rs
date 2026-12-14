// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct WraparoundRisk {
    pub kind: String,
    pub name: String,
    pub xid_age: i64,
    pub pct_of_freeze_max: rust_decimal::Decimal,
    pub pct_of_wraparound: rust_decimal::Decimal,
    pub mxid_age: i64,
    pub mxid_pct_of_freeze_max: rust_decimal::Decimal,
}
pub struct WraparoundRiskBorrowed<'a> {
    pub kind: &'a str,
    pub name: &'a str,
    pub xid_age: i64,
    pub pct_of_freeze_max: rust_decimal::Decimal,
    pub pct_of_wraparound: rust_decimal::Decimal,
    pub mxid_age: i64,
    pub mxid_pct_of_freeze_max: rust_decimal::Decimal,
}
impl<'a> From<WraparoundRiskBorrowed<'a>> for WraparoundRisk {
    fn from(
        WraparoundRiskBorrowed {
            kind,
            name,
            xid_age,
            pct_of_freeze_max,
            pct_of_wraparound,
            mxid_age,
            mxid_pct_of_freeze_max,
        }: WraparoundRiskBorrowed<'a>,
    ) -> Self {
        Self {
            kind: kind.into(),
            name: name.into(),
            xid_age,
            pct_of_freeze_max,
            pct_of_wraparound,
            mxid_age,
            mxid_pct_of_freeze_max,
        }
    }
}
impl WraparoundRisk {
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
                name: "xid_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "pct_of_freeze_max",
                rust_type: "rust_decimal::Decimal",
                pg_type: "pg_catalog.numeric",
            },
            FieldMetadata {
                name: "pct_of_wraparound",
                rust_type: "rust_decimal::Decimal",
                pg_type: "pg_catalog.numeric",
            },
            FieldMetadata {
                name: "mxid_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "mxid_pct_of_freeze_max",
                rust_type: "rust_decimal::Decimal",
                pg_type: "pg_catalog.numeric",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ReplicationSlots {
    pub slot_name: String,
    pub slot_type: String,
    pub database: String,
    pub active: bool,
    pub inactive_for: String,
    pub wal_status: String,
    pub retained_bytes: i64,
    pub safe_wal_size: String,
    pub xmin_age: i64,
    pub catalog_xmin_age: i64,
}
pub struct ReplicationSlotsBorrowed<'a> {
    pub slot_name: &'a str,
    pub slot_type: &'a str,
    pub database: &'a str,
    pub active: bool,
    pub inactive_for: &'a str,
    pub wal_status: &'a str,
    pub retained_bytes: i64,
    pub safe_wal_size: &'a str,
    pub xmin_age: i64,
    pub catalog_xmin_age: i64,
}
impl<'a> From<ReplicationSlotsBorrowed<'a>> for ReplicationSlots {
    fn from(
        ReplicationSlotsBorrowed {
            slot_name,
            slot_type,
            database,
            active,
            inactive_for,
            wal_status,
            retained_bytes,
            safe_wal_size,
            xmin_age,
            catalog_xmin_age,
        }: ReplicationSlotsBorrowed<'a>,
    ) -> Self {
        Self {
            slot_name: slot_name.into(),
            slot_type: slot_type.into(),
            database: database.into(),
            active,
            inactive_for: inactive_for.into(),
            wal_status: wal_status.into(),
            retained_bytes,
            safe_wal_size: safe_wal_size.into(),
            xmin_age,
            catalog_xmin_age,
        }
    }
}
impl ReplicationSlots {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "slot_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "slot_type",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "database",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "active",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "inactive_for",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "wal_status",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "retained_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "safe_wal_size",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "xmin_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "catalog_xmin_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct XminHorizon {
    pub kind: String,
    pub holder: String,
    pub xmin_age: i64,
    pub detail: String,
}
pub struct XminHorizonBorrowed<'a> {
    pub kind: &'a str,
    pub holder: &'a str,
    pub xmin_age: i64,
    pub detail: &'a str,
}
impl<'a> From<XminHorizonBorrowed<'a>> for XminHorizon {
    fn from(
        XminHorizonBorrowed {
            kind,
            holder,
            xmin_age,
            detail,
        }: XminHorizonBorrowed<'a>,
    ) -> Self {
        Self {
            kind: kind.into(),
            holder: holder.into(),
            xmin_age,
            detail: detail.into(),
        }
    }
}
impl XminHorizon {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "kind",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "holder",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "xmin_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "detail",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedXacts {
    pub gid: String,
    pub xid_age: i64,
    pub prepared_for: String,
    pub owner: String,
    pub database: String,
}
pub struct PreparedXactsBorrowed<'a> {
    pub gid: &'a str,
    pub xid_age: i64,
    pub prepared_for: &'a str,
    pub owner: &'a str,
    pub database: &'a str,
}
impl<'a> From<PreparedXactsBorrowed<'a>> for PreparedXacts {
    fn from(
        PreparedXactsBorrowed {
            gid,
            xid_age,
            prepared_for,
            owner,
            database,
        }: PreparedXactsBorrowed<'a>,
    ) -> Self {
        Self {
            gid: gid.into(),
            xid_age,
            prepared_for: prepared_for.into(),
            owner: owner.into(),
            database: database.into(),
        }
    }
}
impl PreparedXacts {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "gid",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "xid_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "prepared_for",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "owner",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "database",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct WaitEvents {
    pub wait_event_type: String,
    pub wait_event: String,
    pub backends: i64,
    pub example_pid: i32,
    pub longest: String,
}
pub struct WaitEventsBorrowed<'a> {
    pub wait_event_type: &'a str,
    pub wait_event: &'a str,
    pub backends: i64,
    pub example_pid: i32,
    pub longest: &'a str,
}
impl<'a> From<WaitEventsBorrowed<'a>> for WaitEvents {
    fn from(
        WaitEventsBorrowed {
            wait_event_type,
            wait_event,
            backends,
            example_pid,
            longest,
        }: WaitEventsBorrowed<'a>,
    ) -> Self {
        Self {
            wait_event_type: wait_event_type.into(),
            wait_event: wait_event.into(),
            backends,
            example_pid,
            longest: longest.into(),
        }
    }
}
impl WaitEvents {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "wait_event_type",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "wait_event",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "backends",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "example_pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "longest",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct WraparoundRiskQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<WraparoundRiskBorrowed, tokio_postgres::Error>,
    mapper: fn(WraparoundRiskBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> WraparoundRiskQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(WraparoundRiskBorrowed) -> R,
    ) -> WraparoundRiskQuery<'c, 'a, 's, C, R, N> {
        WraparoundRiskQuery {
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
pub struct ReplicationSlotsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ReplicationSlotsBorrowed, tokio_postgres::Error>,
    mapper: fn(ReplicationSlotsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ReplicationSlotsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ReplicationSlotsBorrowed) -> R,
    ) -> ReplicationSlotsQuery<'c, 'a, 's, C, R, N> {
        ReplicationSlotsQuery {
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
pub struct XminHorizonQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<XminHorizonBorrowed, tokio_postgres::Error>,
    mapper: fn(XminHorizonBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> XminHorizonQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(XminHorizonBorrowed) -> R,
    ) -> XminHorizonQuery<'c, 'a, 's, C, R, N> {
        XminHorizonQuery {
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
pub struct PreparedXactsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<PreparedXactsBorrowed, tokio_postgres::Error>,
    mapper: fn(PreparedXactsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> PreparedXactsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(PreparedXactsBorrowed) -> R,
    ) -> PreparedXactsQuery<'c, 'a, 's, C, R, N> {
        PreparedXactsQuery {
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
pub struct WaitEventsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<WaitEventsBorrowed, tokio_postgres::Error>,
    mapper: fn(WaitEventsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> WaitEventsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(WaitEventsBorrowed) -> R,
    ) -> WaitEventsQuery<'c, 'a, 's, C, R, N> {
        WaitEventsQuery {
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
pub struct WraparoundRiskStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn wraparound_risk() -> WraparoundRiskStmt {
    WraparoundRiskStmt(
        "WITH limits AS ( SELECT current_setting('autovacuum_freeze_max_age')::float8 AS freeze_max, current_setting('autovacuum_multixact_freeze_max_age')::float8 AS mxid_freeze_max ), objects AS ( SELECT 'database' AS kind, datname::text AS name, age(datfrozenxid)::bigint AS xid_age, mxid_age(datminmxid)::bigint AS mxid_age FROM pg_database WHERE datallowconn UNION ALL SELECT * FROM ( SELECT 'table', (n.nspname || '.' || c.relname)::text, age(c.relfrozenxid)::bigint, mxid_age(c.relminmxid)::bigint FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind IN ('r', 'm', 't') ORDER BY age(c.relfrozenxid) DESC LIMIT 10 ) oldest_tables ) SELECT o.kind, o.name, o.xid_age, round((100 * o.xid_age / l.freeze_max)::numeric, 1) AS pct_of_freeze_max, round((100 * o.xid_age / 2147483648.0)::numeric, 1) AS pct_of_wraparound, o.mxid_age, round((100 * o.mxid_age / l.mxid_freeze_max)::numeric, 1) AS mxid_pct_of_freeze_max FROM objects o, limits l ORDER BY o.xid_age DESC",
        None,
    )
}
impl WraparoundRiskStmt {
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
    ) -> WraparoundRiskQuery<'c, 'a, 's, C, WraparoundRisk, 0> {
        WraparoundRiskQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<WraparoundRiskBorrowed, tokio_postgres::Error> {
                Ok(WraparoundRiskBorrowed {
                    kind: row.try_get(0)?,
                    name: row.try_get(1)?,
                    xid_age: row.try_get(2)?,
                    pct_of_freeze_max: row.try_get(3)?,
                    pct_of_wraparound: row.try_get(4)?,
                    mxid_age: row.try_get(5)?,
                    mxid_pct_of_freeze_max: row.try_get(6)?,
                })
            },
            mapper: |it| WraparoundRisk::from(it),
        }
    }
}
pub struct ReplicationSlotsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn replication_slots() -> ReplicationSlotsStmt {
    ReplicationSlotsStmt(
        "SELECT slot_name::text AS slot_name, slot_type, COALESCE(database::text, '') AS database, active, COALESCE((now() - inactive_since)::text, '') AS inactive_for, COALESCE(wal_status, '') AS wal_status, COALESCE(pg_wal_lsn_diff( CASE WHEN pg_is_in_recovery() THEN pg_last_wal_receive_lsn() ELSE pg_current_wal_lsn() END, restart_lsn), 0)::bigint AS retained_bytes, COALESCE(pg_size_pretty(safe_wal_size), 'no limit') AS safe_wal_size, COALESCE(age(xmin)::bigint, 0) AS xmin_age, COALESCE(age(catalog_xmin)::bigint, 0) AS catalog_xmin_age FROM pg_replication_slots ORDER BY retained_bytes DESC",
        None,
    )
}
impl ReplicationSlotsStmt {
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
    ) -> ReplicationSlotsQuery<'c, 'a, 's, C, ReplicationSlots, 0> {
        ReplicationSlotsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ReplicationSlotsBorrowed, tokio_postgres::Error> {
                Ok(ReplicationSlotsBorrowed {
                    slot_name: row.try_get(0)?,
                    slot_type: row.try_get(1)?,
                    database: row.try_get(2)?,
                    active: row.try_get(3)?,
                    inactive_for: row.try_get(4)?,
                    wal_status: row.try_get(5)?,
                    retained_bytes: row.try_get(6)?,
                    safe_wal_size: row.try_get(7)?,
                    xmin_age: row.try_get(8)?,
                    catalog_xmin_age: row.try_get(9)?,
                })
            },
            mapper: |it| ReplicationSlots::from(it),
        }
    }
}
pub struct XminHorizonStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn xmin_horizon() -> XminHorizonStmt {
    XminHorizonStmt(
        "SELECT kind, holder, xmin_age, detail FROM ( SELECT 'backend' AS kind, pid::text AS holder, age(backend_xmin)::bigint AS xmin_age, concat_ws(' | ', usename, state, left(query, 80)) AS detail FROM pg_stat_activity WHERE backend_xmin IS NOT NULL AND backend_type <> 'walsender' AND pid <> pg_backend_pid() UNION ALL SELECT 'slot xmin', slot_name::text, age(xmin)::bigint, slot_type FROM pg_replication_slots WHERE xmin IS NOT NULL UNION ALL SELECT 'slot catalog_xmin', slot_name::text, age(catalog_xmin)::bigint, slot_type FROM pg_replication_slots WHERE catalog_xmin IS NOT NULL UNION ALL SELECT 'prepared xact', gid, age(transaction)::bigint, concat_ws(' | ', owner, database) FROM pg_prepared_xacts UNION ALL SELECT 'standby feedback', concat_ws(' ', application_name, client_addr), age(backend_xmin)::bigint, state FROM pg_stat_replication WHERE backend_xmin IS NOT NULL ) holders ORDER BY xmin_age DESC LIMIT 20",
        None,
    )
}
impl XminHorizonStmt {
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
    ) -> XminHorizonQuery<'c, 'a, 's, C, XminHorizon, 0> {
        XminHorizonQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<XminHorizonBorrowed, tokio_postgres::Error> {
                    Ok(XminHorizonBorrowed {
                        kind: row.try_get(0)?,
                        holder: row.try_get(1)?,
                        xmin_age: row.try_get(2)?,
                        detail: row.try_get(3)?,
                    })
                },
            mapper: |it| XminHorizon::from(it),
        }
    }
}
pub struct PreparedXactsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn prepared_xacts() -> PreparedXactsStmt {
    PreparedXactsStmt(
        "SELECT gid, age(transaction)::bigint AS xid_age, (now() - prepared)::text AS prepared_for, owner::text AS owner, database::text AS database FROM pg_prepared_xacts ORDER BY prepared",
        None,
    )
}
impl PreparedXactsStmt {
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
    ) -> PreparedXactsQuery<'c, 'a, 's, C, PreparedXacts, 0> {
        PreparedXactsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<PreparedXactsBorrowed, tokio_postgres::Error> {
                    Ok(PreparedXactsBorrowed {
                        gid: row.try_get(0)?,
                        xid_age: row.try_get(1)?,
                        prepared_for: row.try_get(2)?,
                        owner: row.try_get(3)?,
                        database: row.try_get(4)?,
                    })
                },
            mapper: |it| PreparedXacts::from(it),
        }
    }
}
pub struct WaitEventsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn wait_events() -> WaitEventsStmt {
    WaitEventsStmt(
        "SELECT COALESCE(wait_event_type, 'CPU') AS wait_event_type, COALESCE(wait_event, 'running') AS wait_event, count(*)::bigint AS backends, min(pid) AS example_pid, COALESCE(max(now() - query_start)::text, '') AS longest FROM pg_stat_activity WHERE state = 'active' AND pid <> pg_backend_pid() GROUP BY 1, 2 ORDER BY backends DESC, 1, 2",
        None,
    )
}
impl WaitEventsStmt {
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
    ) -> WaitEventsQuery<'c, 'a, 's, C, WaitEvents, 0> {
        WaitEventsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<WaitEventsBorrowed, tokio_postgres::Error> {
                    Ok(WaitEventsBorrowed {
                        wait_event_type: row.try_get(0)?,
                        wait_event: row.try_get(1)?,
                        backends: row.try_get(2)?,
                        example_pid: row.try_get(3)?,
                        longest: row.try_get(4)?,
                    })
                },
            mapper: |it| WaitEvents::from(it),
        }
    }
}
