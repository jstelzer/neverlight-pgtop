// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct HuntContext {
    pub server_version: String,
    pub database: String,
    pub in_recovery: bool,
}
pub struct HuntContextBorrowed<'a> {
    pub server_version: &'a str,
    pub database: &'a str,
    pub in_recovery: bool,
}
impl<'a> From<HuntContextBorrowed<'a>> for HuntContext {
    fn from(
        HuntContextBorrowed {
            server_version,
            database,
            in_recovery,
        }: HuntContextBorrowed<'a>,
    ) -> Self {
        Self {
            server_version: server_version.into(),
            database: database.into(),
            in_recovery,
        }
    }
}
impl HuntContext {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "server_version",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "database",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "in_recovery",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntSlots {
    pub slot_name: String,
    pub slot_type: String,
    pub active: bool,
    pub wal_status: String,
    pub retained_bytes: i64,
    pub keep_limit_mb: i64,
}
pub struct HuntSlotsBorrowed<'a> {
    pub slot_name: &'a str,
    pub slot_type: &'a str,
    pub active: bool,
    pub wal_status: &'a str,
    pub retained_bytes: i64,
    pub keep_limit_mb: i64,
}
impl<'a> From<HuntSlotsBorrowed<'a>> for HuntSlots {
    fn from(
        HuntSlotsBorrowed {
            slot_name,
            slot_type,
            active,
            wal_status,
            retained_bytes,
            keep_limit_mb,
        }: HuntSlotsBorrowed<'a>,
    ) -> Self {
        Self {
            slot_name: slot_name.into(),
            slot_type: slot_type.into(),
            active,
            wal_status: wal_status.into(),
            retained_bytes,
            keep_limit_mb,
        }
    }
}
impl HuntSlots {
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
                name: "active",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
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
                name: "keep_limit_mb",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntArchiver {
    pub archive_mode: String,
    pub failed_count: i64,
    pub failing: bool,
    pub last_failed_wal: String,
}
pub struct HuntArchiverBorrowed<'a> {
    pub archive_mode: &'a str,
    pub failed_count: i64,
    pub failing: bool,
    pub last_failed_wal: &'a str,
}
impl<'a> From<HuntArchiverBorrowed<'a>> for HuntArchiver {
    fn from(
        HuntArchiverBorrowed {
            archive_mode,
            failed_count,
            failing,
            last_failed_wal,
        }: HuntArchiverBorrowed<'a>,
    ) -> Self {
        Self {
            archive_mode: archive_mode.into(),
            failed_count,
            failing,
            last_failed_wal: last_failed_wal.into(),
        }
    }
}
impl HuntArchiver {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "archive_mode",
                rust_type: "String",
                pg_type: "pg_catalog.text",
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
                name: "last_failed_wal",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntWraparound {
    pub kind: String,
    pub name: String,
    pub xid_age: i64,
    pub mxid_age: i64,
    pub freeze_max: i64,
    pub mxid_freeze_max: i64,
}
pub struct HuntWraparoundBorrowed<'a> {
    pub kind: &'a str,
    pub name: &'a str,
    pub xid_age: i64,
    pub mxid_age: i64,
    pub freeze_max: i64,
    pub mxid_freeze_max: i64,
}
impl<'a> From<HuntWraparoundBorrowed<'a>> for HuntWraparound {
    fn from(
        HuntWraparoundBorrowed {
            kind,
            name,
            xid_age,
            mxid_age,
            freeze_max,
            mxid_freeze_max,
        }: HuntWraparoundBorrowed<'a>,
    ) -> Self {
        Self {
            kind: kind.into(),
            name: name.into(),
            xid_age,
            mxid_age,
            freeze_max,
            mxid_freeze_max,
        }
    }
}
impl HuntWraparound {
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
                name: "mxid_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "freeze_max",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "mxid_freeze_max",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntPrepared {
    pub gid: String,
    pub owner: String,
    pub database: String,
    pub age_seconds: f64,
    pub xid_age: i64,
}
pub struct HuntPreparedBorrowed<'a> {
    pub gid: &'a str,
    pub owner: &'a str,
    pub database: &'a str,
    pub age_seconds: f64,
    pub xid_age: i64,
}
impl<'a> From<HuntPreparedBorrowed<'a>> for HuntPrepared {
    fn from(
        HuntPreparedBorrowed {
            gid,
            owner,
            database,
            age_seconds,
            xid_age,
        }: HuntPreparedBorrowed<'a>,
    ) -> Self {
        Self {
            gid: gid.into(),
            owner: owner.into(),
            database: database.into(),
            age_seconds,
            xid_age,
        }
    }
}
impl HuntPrepared {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "gid",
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
            FieldMetadata {
                name: "age_seconds",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "xid_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntSettings {
    pub fsync: String,
    pub full_page_writes: String,
    pub synchronous_commit: String,
    pub autovacuum: String,
    pub track_counts: String,
}
pub struct HuntSettingsBorrowed<'a> {
    pub fsync: &'a str,
    pub full_page_writes: &'a str,
    pub synchronous_commit: &'a str,
    pub autovacuum: &'a str,
    pub track_counts: &'a str,
}
impl<'a> From<HuntSettingsBorrowed<'a>> for HuntSettings {
    fn from(
        HuntSettingsBorrowed {
            fsync,
            full_page_writes,
            synchronous_commit,
            autovacuum,
            track_counts,
        }: HuntSettingsBorrowed<'a>,
    ) -> Self {
        Self {
            fsync: fsync.into(),
            full_page_writes: full_page_writes.into(),
            synchronous_commit: synchronous_commit.into(),
            autovacuum: autovacuum.into(),
            track_counts: track_counts.into(),
        }
    }
}
impl HuntSettings {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "fsync",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "full_page_writes",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "synchronous_commit",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "autovacuum",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "track_counts",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntAutovacuumOff {
    pub table_name: String,
    pub part: String,
}
pub struct HuntAutovacuumOffBorrowed<'a> {
    pub table_name: &'a str,
    pub part: &'a str,
}
impl<'a> From<HuntAutovacuumOffBorrowed<'a>> for HuntAutovacuumOff {
    fn from(HuntAutovacuumOffBorrowed { table_name, part }: HuntAutovacuumOffBorrowed<'a>) -> Self {
        Self {
            table_name: table_name.into(),
            part: part.into(),
        }
    }
}
impl HuntAutovacuumOff {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "part",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct HuntContextQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntContextBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntContextBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntContextQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntContextBorrowed) -> R,
    ) -> HuntContextQuery<'c, 'a, 's, C, R, N> {
        HuntContextQuery {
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
pub struct HuntSlotsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntSlotsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntSlotsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntSlotsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(HuntSlotsBorrowed) -> R) -> HuntSlotsQuery<'c, 'a, 's, C, R, N> {
        HuntSlotsQuery {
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
pub struct HuntArchiverQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntArchiverBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntArchiverBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntArchiverQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntArchiverBorrowed) -> R,
    ) -> HuntArchiverQuery<'c, 'a, 's, C, R, N> {
        HuntArchiverQuery {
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
pub struct HuntWraparoundQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntWraparoundBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntWraparoundBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntWraparoundQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntWraparoundBorrowed) -> R,
    ) -> HuntWraparoundQuery<'c, 'a, 's, C, R, N> {
        HuntWraparoundQuery {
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
pub struct HuntPreparedQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntPreparedBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntPreparedBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntPreparedQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntPreparedBorrowed) -> R,
    ) -> HuntPreparedQuery<'c, 'a, 's, C, R, N> {
        HuntPreparedQuery {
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
pub struct I64Query<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<i64, tokio_postgres::Error>,
    mapper: fn(i64) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> I64Query<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(i64) -> R) -> I64Query<'c, 'a, 's, C, R, N> {
        I64Query {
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
pub struct HuntSettingsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntSettingsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntSettingsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntSettingsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntSettingsBorrowed) -> R,
    ) -> HuntSettingsQuery<'c, 'a, 's, C, R, N> {
        HuntSettingsQuery {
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
pub struct HuntAutovacuumOffQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntAutovacuumOffBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntAutovacuumOffBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntAutovacuumOffQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntAutovacuumOffBorrowed) -> R,
    ) -> HuntAutovacuumOffQuery<'c, 'a, 's, C, R, N> {
        HuntAutovacuumOffQuery {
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
pub struct HuntContextStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_context() -> HuntContextStmt {
    HuntContextStmt(
        "SELECT current_setting('server_version') AS server_version, current_database()::text AS database, pg_is_in_recovery() AS in_recovery",
        None,
    )
}
impl HuntContextStmt {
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
    ) -> HuntContextQuery<'c, 'a, 's, C, HuntContext, 0> {
        HuntContextQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntContextBorrowed, tokio_postgres::Error> {
                    Ok(HuntContextBorrowed {
                        server_version: row.try_get(0)?,
                        database: row.try_get(1)?,
                        in_recovery: row.try_get(2)?,
                    })
                },
            mapper: |it| HuntContext::from(it),
        }
    }
}
pub struct HuntSlotsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_slots() -> HuntSlotsStmt {
    HuntSlotsStmt(
        "SELECT slot_name::text AS slot_name, slot_type, active, COALESCE(wal_status, '') AS wal_status, COALESCE(pg_wal_lsn_diff( CASE WHEN pg_is_in_recovery() THEN pg_last_wal_receive_lsn() ELSE pg_current_wal_lsn() END, restart_lsn), 0)::bigint AS retained_bytes, (SELECT setting::bigint FROM pg_settings WHERE name = 'max_slot_wal_keep_size') AS keep_limit_mb FROM pg_replication_slots ORDER BY slot_name",
        None,
    )
}
impl HuntSlotsStmt {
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
    ) -> HuntSlotsQuery<'c, 'a, 's, C, HuntSlots, 0> {
        HuntSlotsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntSlotsBorrowed, tokio_postgres::Error> {
                    Ok(HuntSlotsBorrowed {
                        slot_name: row.try_get(0)?,
                        slot_type: row.try_get(1)?,
                        active: row.try_get(2)?,
                        wal_status: row.try_get(3)?,
                        retained_bytes: row.try_get(4)?,
                        keep_limit_mb: row.try_get(5)?,
                    })
                },
            mapper: |it| HuntSlots::from(it),
        }
    }
}
pub struct HuntArchiverStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_archiver() -> HuntArchiverStmt {
    HuntArchiverStmt(
        "SELECT current_setting('archive_mode') AS archive_mode, failed_count, (last_failed_time IS NOT NULL AND (last_archived_time IS NULL OR last_failed_time > last_archived_time)) AS failing, COALESCE(last_failed_wal, '') AS last_failed_wal FROM pg_stat_archiver",
        None,
    )
}
impl HuntArchiverStmt {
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
    ) -> HuntArchiverQuery<'c, 'a, 's, C, HuntArchiver, 0> {
        HuntArchiverQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntArchiverBorrowed, tokio_postgres::Error> {
                    Ok(HuntArchiverBorrowed {
                        archive_mode: row.try_get(0)?,
                        failed_count: row.try_get(1)?,
                        failing: row.try_get(2)?,
                        last_failed_wal: row.try_get(3)?,
                    })
                },
            mapper: |it| HuntArchiver::from(it),
        }
    }
}
pub struct HuntWraparoundStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_wraparound() -> HuntWraparoundStmt {
    HuntWraparoundStmt(
        "WITH objects AS ( SELECT 'database' AS kind, datname::text AS name, age(datfrozenxid)::bigint AS xid_age, mxid_age(datminmxid)::bigint AS mxid_age FROM pg_database WHERE datallowconn UNION ALL SELECT * FROM ( SELECT 'table', (n.nspname || '.' || c.relname)::text, age(c.relfrozenxid)::bigint, mxid_age(c.relminmxid)::bigint FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind IN ('r', 'm', 't') ORDER BY age(c.relfrozenxid) DESC LIMIT 10 ) oldest_tables ) SELECT kind, name, xid_age, mxid_age, current_setting('autovacuum_freeze_max_age')::bigint AS freeze_max, current_setting('autovacuum_multixact_freeze_max_age')::bigint AS mxid_freeze_max FROM objects ORDER BY xid_age DESC",
        None,
    )
}
impl HuntWraparoundStmt {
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
    ) -> HuntWraparoundQuery<'c, 'a, 's, C, HuntWraparound, 0> {
        HuntWraparoundQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntWraparoundBorrowed, tokio_postgres::Error> {
                Ok(HuntWraparoundBorrowed {
                    kind: row.try_get(0)?,
                    name: row.try_get(1)?,
                    xid_age: row.try_get(2)?,
                    mxid_age: row.try_get(3)?,
                    freeze_max: row.try_get(4)?,
                    mxid_freeze_max: row.try_get(5)?,
                })
            },
            mapper: |it| HuntWraparound::from(it),
        }
    }
}
pub struct HuntPreparedStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_prepared() -> HuntPreparedStmt {
    HuntPreparedStmt(
        "SELECT gid, owner::text AS owner, database::text AS database, EXTRACT(EPOCH FROM now() - prepared)::float8 AS age_seconds, age(transaction)::bigint AS xid_age FROM pg_prepared_xacts ORDER BY prepared",
        None,
    )
}
impl HuntPreparedStmt {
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
    ) -> HuntPreparedQuery<'c, 'a, 's, C, HuntPrepared, 0> {
        HuntPreparedQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntPreparedBorrowed, tokio_postgres::Error> {
                    Ok(HuntPreparedBorrowed {
                        gid: row.try_get(0)?,
                        owner: row.try_get(1)?,
                        database: row.try_get(2)?,
                        age_seconds: row.try_get(3)?,
                        xid_age: row.try_get(4)?,
                    })
                },
            mapper: |it| HuntPrepared::from(it),
        }
    }
}
pub struct HuntUnreadableSequencesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_unreadable_sequences() -> HuntUnreadableSequencesStmt {
    HuntUnreadableSequencesStmt(
        "SELECT count(*)::bigint AS unreadable FROM pg_class c WHERE CASE WHEN c.relkind = 'S' THEN NOT has_sequence_privilege(c.oid, 'SELECT, USAGE') ELSE false END",
        None,
    )
}
impl HuntUnreadableSequencesStmt {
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
    ) -> I64Query<'c, 'a, 's, C, i64, 0> {
        I64Query {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct HuntSettingsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_settings() -> HuntSettingsStmt {
    HuntSettingsStmt(
        "SELECT current_setting('fsync') AS fsync, current_setting('full_page_writes') AS full_page_writes, current_setting('synchronous_commit') AS synchronous_commit, current_setting('autovacuum') AS autovacuum, current_setting('track_counts') AS track_counts",
        None,
    )
}
impl HuntSettingsStmt {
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
    ) -> HuntSettingsQuery<'c, 'a, 's, C, HuntSettings, 0> {
        HuntSettingsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntSettingsBorrowed, tokio_postgres::Error> {
                    Ok(HuntSettingsBorrowed {
                        fsync: row.try_get(0)?,
                        full_page_writes: row.try_get(1)?,
                        synchronous_commit: row.try_get(2)?,
                        autovacuum: row.try_get(3)?,
                        track_counts: row.try_get(4)?,
                    })
                },
            mapper: |it| HuntSettings::from(it),
        }
    }
}
pub struct HuntAutovacuumOffStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_autovacuum_off() -> HuntAutovacuumOffStmt {
    HuntAutovacuumOffStmt(
        "SELECT (n.nspname || '.' || c.relname)::text AS table_name, CASE WHEN 'autovacuum_enabled=false' = ANY (c.reloptions) THEN 'table' ELSE 'toast' END AS part FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind IN ('r', 'm') AND ('autovacuum_enabled=false' = ANY (c.reloptions) OR EXISTS (SELECT 1 FROM pg_class t WHERE t.oid = c.reltoastrelid AND 'autovacuum_enabled=false' = ANY (t.reloptions)) OR 'toast.autovacuum_enabled=false' = ANY (c.reloptions)) ORDER BY table_name",
        None,
    )
}
impl HuntAutovacuumOffStmt {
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
    ) -> HuntAutovacuumOffQuery<'c, 'a, 's, C, HuntAutovacuumOff, 0> {
        HuntAutovacuumOffQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntAutovacuumOffBorrowed, tokio_postgres::Error> {
                Ok(HuntAutovacuumOffBorrowed {
                    table_name: row.try_get(0)?,
                    part: row.try_get(1)?,
                })
            },
            mapper: |it| HuntAutovacuumOff::from(it),
        }
    }
}
