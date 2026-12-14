// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct DatabaseSizes {
    pub datname: String,
    pub size_bytes: i64,
}
pub struct DatabaseSizesBorrowed<'a> {
    pub datname: &'a str,
    pub size_bytes: i64,
}
impl<'a> From<DatabaseSizesBorrowed<'a>> for DatabaseSizes {
    fn from(
        DatabaseSizesBorrowed {
            datname,
            size_bytes,
        }: DatabaseSizesBorrowed<'a>,
    ) -> Self {
        Self {
            datname: datname.into(),
            size_bytes,
        }
    }
}
impl DatabaseSizes {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "datname",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "size_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AutoVacuumStats {
    pub database_name: String,
    pub schema_name: String,
    pub table_name: String,
    pub pid: i32,
    pub phase: String,
    pub heap_blks_total: i64,
    pub heap_blks_scanned: i64,
    pub heap_blks_vacuumed: i64,
    pub index_vacuum_count: i64,
    pub dead_item_ids: i64,
    pub backend_start: String,
    pub backend_age: i64,
}
pub struct AutoVacuumStatsBorrowed<'a> {
    pub database_name: &'a str,
    pub schema_name: &'a str,
    pub table_name: &'a str,
    pub pid: i32,
    pub phase: &'a str,
    pub heap_blks_total: i64,
    pub heap_blks_scanned: i64,
    pub heap_blks_vacuumed: i64,
    pub index_vacuum_count: i64,
    pub dead_item_ids: i64,
    pub backend_start: &'a str,
    pub backend_age: i64,
}
impl<'a> From<AutoVacuumStatsBorrowed<'a>> for AutoVacuumStats {
    fn from(
        AutoVacuumStatsBorrowed {
            database_name,
            schema_name,
            table_name,
            pid,
            phase,
            heap_blks_total,
            heap_blks_scanned,
            heap_blks_vacuumed,
            index_vacuum_count,
            dead_item_ids,
            backend_start,
            backend_age,
        }: AutoVacuumStatsBorrowed<'a>,
    ) -> Self {
        Self {
            database_name: database_name.into(),
            schema_name: schema_name.into(),
            table_name: table_name.into(),
            pid,
            phase: phase.into(),
            heap_blks_total,
            heap_blks_scanned,
            heap_blks_vacuumed,
            index_vacuum_count,
            dead_item_ids,
            backend_start: backend_start.into(),
            backend_age,
        }
    }
}
impl AutoVacuumStats {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "database_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "schema_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "phase",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "heap_blks_total",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "heap_blks_scanned",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "heap_blks_vacuumed",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "index_vacuum_count",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "dead_item_ids",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "backend_start",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "backend_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CheckpointStats {
    pub timed: i64,
    pub requested: i64,
    pub requested_pct: f64,
    pub write_ms: i64,
    pub sync_ms: i64,
    pub avg_ms_per_checkpoint: i64,
    pub buffers_written: i64,
    pub restartpoints: i64,
    pub since_reset: String,
}
pub struct CheckpointStatsBorrowed<'a> {
    pub timed: i64,
    pub requested: i64,
    pub requested_pct: f64,
    pub write_ms: i64,
    pub sync_ms: i64,
    pub avg_ms_per_checkpoint: i64,
    pub buffers_written: i64,
    pub restartpoints: i64,
    pub since_reset: &'a str,
}
impl<'a> From<CheckpointStatsBorrowed<'a>> for CheckpointStats {
    fn from(
        CheckpointStatsBorrowed {
            timed,
            requested,
            requested_pct,
            write_ms,
            sync_ms,
            avg_ms_per_checkpoint,
            buffers_written,
            restartpoints,
            since_reset,
        }: CheckpointStatsBorrowed<'a>,
    ) -> Self {
        Self {
            timed,
            requested,
            requested_pct,
            write_ms,
            sync_ms,
            avg_ms_per_checkpoint,
            buffers_written,
            restartpoints,
            since_reset: since_reset.into(),
        }
    }
}
impl CheckpointStats {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "timed",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "requested",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "requested_pct",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "write_ms",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "sync_ms",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "avg_ms_per_checkpoint",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "buffers_written",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "restartpoints",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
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
pub struct IoStats {
    pub backend_type: String,
    pub object: String,
    pub context: String,
    pub reads: i64,
    pub read_ms: i64,
    pub writes: i64,
    pub write_ms: i64,
    pub extends: i64,
    pub hits: i64,
    pub hit_pct: f64,
    pub evictions: i64,
    pub fsyncs: i64,
}
pub struct IoStatsBorrowed<'a> {
    pub backend_type: &'a str,
    pub object: &'a str,
    pub context: &'a str,
    pub reads: i64,
    pub read_ms: i64,
    pub writes: i64,
    pub write_ms: i64,
    pub extends: i64,
    pub hits: i64,
    pub hit_pct: f64,
    pub evictions: i64,
    pub fsyncs: i64,
}
impl<'a> From<IoStatsBorrowed<'a>> for IoStats {
    fn from(
        IoStatsBorrowed {
            backend_type,
            object,
            context,
            reads,
            read_ms,
            writes,
            write_ms,
            extends,
            hits,
            hit_pct,
            evictions,
            fsyncs,
        }: IoStatsBorrowed<'a>,
    ) -> Self {
        Self {
            backend_type: backend_type.into(),
            object: object.into(),
            context: context.into(),
            reads,
            read_ms,
            writes,
            write_ms,
            extends,
            hits,
            hit_pct,
            evictions,
            fsyncs,
        }
    }
}
impl IoStats {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "backend_type",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "object",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "context",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "reads",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "read_ms",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "writes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "write_ms",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "extends",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "hits",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "hit_pct",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "evictions",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "fsyncs",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct IndexBloat {
    pub index_name: String,
    pub index_size_bytes: i64,
}
pub struct IndexBloatBorrowed<'a> {
    pub index_name: &'a str,
    pub index_size_bytes: i64,
}
impl<'a> From<IndexBloatBorrowed<'a>> for IndexBloat {
    fn from(
        IndexBloatBorrowed {
            index_name,
            index_size_bytes,
        }: IndexBloatBorrowed<'a>,
    ) -> Self {
        Self {
            index_name: index_name.into(),
            index_size_bytes,
        }
    }
}
impl IndexBloat {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "index_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "index_size_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ToastStats {
    pub schema_name: String,
    pub table_name: String,
    pub toast_schema: String,
    pub toast_table_name: String,
    pub toast_total_bytes: i64,
    pub toast_table_bytes: i64,
    pub toast_index_bytes: i64,
    pub toast_live_tuples: i64,
    pub toast_dead_tuples: i64,
    pub last_autovacuum: String,
    pub last_vacuum: String,
    pub last_analyze: String,
    pub last_autoanalyze: String,
}
pub struct ToastStatsBorrowed<'a> {
    pub schema_name: &'a str,
    pub table_name: &'a str,
    pub toast_schema: &'a str,
    pub toast_table_name: &'a str,
    pub toast_total_bytes: i64,
    pub toast_table_bytes: i64,
    pub toast_index_bytes: i64,
    pub toast_live_tuples: i64,
    pub toast_dead_tuples: i64,
    pub last_autovacuum: &'a str,
    pub last_vacuum: &'a str,
    pub last_analyze: &'a str,
    pub last_autoanalyze: &'a str,
}
impl<'a> From<ToastStatsBorrowed<'a>> for ToastStats {
    fn from(
        ToastStatsBorrowed {
            schema_name,
            table_name,
            toast_schema,
            toast_table_name,
            toast_total_bytes,
            toast_table_bytes,
            toast_index_bytes,
            toast_live_tuples,
            toast_dead_tuples,
            last_autovacuum,
            last_vacuum,
            last_analyze,
            last_autoanalyze,
        }: ToastStatsBorrowed<'a>,
    ) -> Self {
        Self {
            schema_name: schema_name.into(),
            table_name: table_name.into(),
            toast_schema: toast_schema.into(),
            toast_table_name: toast_table_name.into(),
            toast_total_bytes,
            toast_table_bytes,
            toast_index_bytes,
            toast_live_tuples,
            toast_dead_tuples,
            last_autovacuum: last_autovacuum.into(),
            last_vacuum: last_vacuum.into(),
            last_analyze: last_analyze.into(),
            last_autoanalyze: last_autoanalyze.into(),
        }
    }
}
impl ToastStats {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "schema_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "toast_schema",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "toast_table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "toast_total_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "toast_table_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "toast_index_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "toast_live_tuples",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "toast_dead_tuples",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "last_autovacuum",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "last_vacuum",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "last_analyze",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "last_autoanalyze",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct TableBloat {
    pub schema: String,
    pub table: String,
    pub live_bytes: i64,
    pub dead_bytes: i64,
    pub bloat_ratio: f64,
}
pub struct TableBloatBorrowed<'a> {
    pub schema: &'a str,
    pub table: &'a str,
    pub live_bytes: i64,
    pub dead_bytes: i64,
    pub bloat_ratio: f64,
}
impl<'a> From<TableBloatBorrowed<'a>> for TableBloat {
    fn from(
        TableBloatBorrowed {
            schema,
            table,
            live_bytes,
            dead_bytes,
            bloat_ratio,
        }: TableBloatBorrowed<'a>,
    ) -> Self {
        Self {
            schema: schema.into(),
            table: table.into(),
            live_bytes,
            dead_bytes,
            bloat_ratio,
        }
    }
}
impl TableBloat {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "schema",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "table",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "live_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "dead_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "bloat_ratio",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigCheck {
    pub name: String,
    pub current_value: String,
    pub unit: String,
    pub source: String,
    pub pending_restart: bool,
    pub section: String,
    pub note: String,
    pub severity: String,
}
pub struct ConfigCheckBorrowed<'a> {
    pub name: &'a str,
    pub current_value: &'a str,
    pub unit: &'a str,
    pub source: &'a str,
    pub pending_restart: bool,
    pub section: &'a str,
    pub note: &'a str,
    pub severity: &'a str,
}
impl<'a> From<ConfigCheckBorrowed<'a>> for ConfigCheck {
    fn from(
        ConfigCheckBorrowed {
            name,
            current_value,
            unit,
            source,
            pending_restart,
            section,
            note,
            severity,
        }: ConfigCheckBorrowed<'a>,
    ) -> Self {
        Self {
            name: name.into(),
            current_value: current_value.into(),
            unit: unit.into(),
            source: source.into(),
            pending_restart,
            section: section.into(),
            note: note.into(),
            severity: severity.into(),
        }
    }
}
impl ConfigCheck {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "current_value",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "unit",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "source",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "pending_restart",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "section",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "note",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "severity",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaBySize {
    pub schema_name: String,
    pub total_size: String,
    pub total_size_bytes: i64,
}
pub struct SchemaBySizeBorrowed<'a> {
    pub schema_name: &'a str,
    pub total_size: &'a str,
    pub total_size_bytes: i64,
}
impl<'a> From<SchemaBySizeBorrowed<'a>> for SchemaBySize {
    fn from(
        SchemaBySizeBorrowed {
            schema_name,
            total_size,
            total_size_bytes,
        }: SchemaBySizeBorrowed<'a>,
    ) -> Self {
        Self {
            schema_name: schema_name.into(),
            total_size: total_size.into(),
            total_size_bytes,
        }
    }
}
impl SchemaBySize {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "schema_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "total_size",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "total_size_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct DatabaseSizesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<DatabaseSizesBorrowed, tokio_postgres::Error>,
    mapper: fn(DatabaseSizesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> DatabaseSizesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(DatabaseSizesBorrowed) -> R,
    ) -> DatabaseSizesQuery<'c, 'a, 's, C, R, N> {
        DatabaseSizesQuery {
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
pub struct AutoVacuumStatsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<AutoVacuumStatsBorrowed, tokio_postgres::Error>,
    mapper: fn(AutoVacuumStatsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> AutoVacuumStatsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(AutoVacuumStatsBorrowed) -> R,
    ) -> AutoVacuumStatsQuery<'c, 'a, 's, C, R, N> {
        AutoVacuumStatsQuery {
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
pub struct CheckpointStatsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<CheckpointStatsBorrowed, tokio_postgres::Error>,
    mapper: fn(CheckpointStatsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CheckpointStatsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(CheckpointStatsBorrowed) -> R,
    ) -> CheckpointStatsQuery<'c, 'a, 's, C, R, N> {
        CheckpointStatsQuery {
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
pub struct IoStatsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<IoStatsBorrowed, tokio_postgres::Error>,
    mapper: fn(IoStatsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> IoStatsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(IoStatsBorrowed) -> R) -> IoStatsQuery<'c, 'a, 's, C, R, N> {
        IoStatsQuery {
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
pub struct IndexBloatQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<IndexBloatBorrowed, tokio_postgres::Error>,
    mapper: fn(IndexBloatBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> IndexBloatQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(IndexBloatBorrowed) -> R,
    ) -> IndexBloatQuery<'c, 'a, 's, C, R, N> {
        IndexBloatQuery {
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
pub struct ToastStatsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ToastStatsBorrowed, tokio_postgres::Error>,
    mapper: fn(ToastStatsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ToastStatsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ToastStatsBorrowed) -> R,
    ) -> ToastStatsQuery<'c, 'a, 's, C, R, N> {
        ToastStatsQuery {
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
pub struct TableBloatQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<TableBloatBorrowed, tokio_postgres::Error>,
    mapper: fn(TableBloatBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> TableBloatQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(TableBloatBorrowed) -> R,
    ) -> TableBloatQuery<'c, 'a, 's, C, R, N> {
        TableBloatQuery {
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
pub struct ConfigCheckQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ConfigCheckBorrowed, tokio_postgres::Error>,
    mapper: fn(ConfigCheckBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ConfigCheckQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ConfigCheckBorrowed) -> R,
    ) -> ConfigCheckQuery<'c, 'a, 's, C, R, N> {
        ConfigCheckQuery {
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
pub struct SchemaBySizeQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<SchemaBySizeBorrowed, tokio_postgres::Error>,
    mapper: fn(SchemaBySizeBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SchemaBySizeQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SchemaBySizeBorrowed) -> R,
    ) -> SchemaBySizeQuery<'c, 'a, 's, C, R, N> {
        SchemaBySizeQuery {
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
pub struct DatabaseSizesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn database_sizes() -> DatabaseSizesStmt {
    DatabaseSizesStmt(
        "SELECT datname::text, pg_database_size(datname) AS size_bytes FROM pg_database ORDER BY size_bytes DESC",
        None,
    )
}
impl DatabaseSizesStmt {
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
    ) -> DatabaseSizesQuery<'c, 'a, 's, C, DatabaseSizes, 0> {
        DatabaseSizesQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<DatabaseSizesBorrowed, tokio_postgres::Error> {
                    Ok(DatabaseSizesBorrowed {
                        datname: row.try_get(0)?,
                        size_bytes: row.try_get(1)?,
                    })
                },
            mapper: |it| DatabaseSizes::from(it),
        }
    }
}
pub struct AutoVacuumStatsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn auto_vacuum_stats() -> AutoVacuumStatsStmt {
    AutoVacuumStatsStmt(
        "SELECT a.datname::text            AS database_name, n.nspname::text            AS schema_name, c.relname::text            AS table_name, p.pid, p.phase, p.heap_blks_total, p.heap_blks_scanned, p.heap_blks_vacuumed, p.index_vacuum_count, p.num_dead_item_ids        AS dead_item_ids, a.backend_start::text      AS backend_start, EXTRACT(EPOCH FROM (now() - a.backend_start))::bigint as backend_age FROM pg_stat_progress_vacuum AS p JOIN pg_stat_activity       AS a ON a.pid = p.pid JOIN pg_class               AS c ON c.oid = p.relid JOIN pg_namespace           AS n ON n.oid = c.relnamespace WHERE a.backend_type LIKE 'autovacuum%' ORDER BY a.datname::text, n.nspname::text, c.relname::text",
        None,
    )
}
impl AutoVacuumStatsStmt {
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
    ) -> AutoVacuumStatsQuery<'c, 'a, 's, C, AutoVacuumStats, 0> {
        AutoVacuumStatsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<AutoVacuumStatsBorrowed, tokio_postgres::Error> {
                Ok(AutoVacuumStatsBorrowed {
                    database_name: row.try_get(0)?,
                    schema_name: row.try_get(1)?,
                    table_name: row.try_get(2)?,
                    pid: row.try_get(3)?,
                    phase: row.try_get(4)?,
                    heap_blks_total: row.try_get(5)?,
                    heap_blks_scanned: row.try_get(6)?,
                    heap_blks_vacuumed: row.try_get(7)?,
                    index_vacuum_count: row.try_get(8)?,
                    dead_item_ids: row.try_get(9)?,
                    backend_start: row.try_get(10)?,
                    backend_age: row.try_get(11)?,
                })
            },
            mapper: |it| AutoVacuumStats::from(it),
        }
    }
}
pub struct CheckpointStatsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn checkpoint_stats() -> CheckpointStatsStmt {
    CheckpointStatsStmt(
        "SELECT num_timed AS timed, num_requested AS requested, COALESCE(round(100.0 * num_requested / NULLIF(num_timed + num_requested, 0), 1), 0)::float8 AS requested_pct, round(write_time)::bigint AS write_ms, round(sync_time)::bigint AS sync_ms, COALESCE(round((write_time + sync_time) / NULLIF(num_timed + num_requested, 0)), 0)::bigint AS avg_ms_per_checkpoint, buffers_written, restartpoints_timed + restartpoints_req AS restartpoints, COALESCE((now() - stats_reset)::text, 'never') AS since_reset FROM pg_stat_checkpointer",
        None,
    )
}
impl CheckpointStatsStmt {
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
    ) -> CheckpointStatsQuery<'c, 'a, 's, C, CheckpointStats, 0> {
        CheckpointStatsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<CheckpointStatsBorrowed, tokio_postgres::Error> {
                Ok(CheckpointStatsBorrowed {
                    timed: row.try_get(0)?,
                    requested: row.try_get(1)?,
                    requested_pct: row.try_get(2)?,
                    write_ms: row.try_get(3)?,
                    sync_ms: row.try_get(4)?,
                    avg_ms_per_checkpoint: row.try_get(5)?,
                    buffers_written: row.try_get(6)?,
                    restartpoints: row.try_get(7)?,
                    since_reset: row.try_get(8)?,
                })
            },
            mapper: |it| CheckpointStats::from(it),
        }
    }
}
pub struct IoStatsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn io_stats() -> IoStatsStmt {
    IoStatsStmt(
        "SELECT backend_type, object, context, COALESCE(reads, 0) AS reads, COALESCE(round(read_time), 0)::bigint AS read_ms, COALESCE(writes, 0) AS writes, COALESCE(round(write_time), 0)::bigint AS write_ms, COALESCE(extends, 0) AS extends, COALESCE(hits, 0) AS hits, COALESCE(round(100.0 * hits / NULLIF(hits + reads, 0), 1), 0)::float8 AS hit_pct, COALESCE(evictions, 0) AS evictions, COALESCE(fsyncs, 0) AS fsyncs FROM pg_stat_io WHERE COALESCE(reads, 0) + COALESCE(writes, 0) + COALESCE(extends, 0) + COALESCE(fsyncs, 0) > 0 ORDER BY COALESCE(reads, 0) + COALESCE(writes, 0) + COALESCE(extends, 0) DESC, backend_type, object, context LIMIT 30",
        None,
    )
}
impl IoStatsStmt {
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
    ) -> IoStatsQuery<'c, 'a, 's, C, IoStats, 0> {
        IoStatsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<IoStatsBorrowed, tokio_postgres::Error> {
                    Ok(IoStatsBorrowed {
                        backend_type: row.try_get(0)?,
                        object: row.try_get(1)?,
                        context: row.try_get(2)?,
                        reads: row.try_get(3)?,
                        read_ms: row.try_get(4)?,
                        writes: row.try_get(5)?,
                        write_ms: row.try_get(6)?,
                        extends: row.try_get(7)?,
                        hits: row.try_get(8)?,
                        hit_pct: row.try_get(9)?,
                        evictions: row.try_get(10)?,
                        fsyncs: row.try_get(11)?,
                    })
                },
            mapper: |it| IoStats::from(it),
        }
    }
}
pub struct IndexBloatStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn index_bloat() -> IndexBloatStmt {
    IndexBloatStmt(
        "SELECT relname::text AS index_name, pg_relation_size(oid) AS index_size_bytes FROM pg_class WHERE relkind = 'i' ORDER BY index_size_bytes DESC",
        None,
    )
}
impl IndexBloatStmt {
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
    ) -> IndexBloatQuery<'c, 'a, 's, C, IndexBloat, 0> {
        IndexBloatQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<IndexBloatBorrowed, tokio_postgres::Error> {
                    Ok(IndexBloatBorrowed {
                        index_name: row.try_get(0)?,
                        index_size_bytes: row.try_get(1)?,
                    })
                },
            mapper: |it| IndexBloat::from(it),
        }
    }
}
pub struct ToastStatsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn toast_stats() -> ToastStatsStmt {
    ToastStatsStmt(
        "WITH base AS ( SELECT n.nspname::text AS schema_name, c.relname::text AS table_name, c.oid           AS table_oid, c.reltoastrelid AS toast_oid FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind = 'r' AND n.nspname NOT IN ('pg_catalog','information_schema','pg_toast') AND c.reltoastrelid <> 0 ), toast AS ( SELECT b.schema_name, b.table_name, b.table_oid, b.toast_oid, tn.nspname::text  AS toast_schema, tc.relname::text  AS toast_table_name, pg_relation_size(b.toast_oid) AS toast_table_bytes, pg_indexes_size(b.toast_oid)  AS toast_index_bytes FROM base b JOIN pg_class tc      ON tc.oid = b.toast_oid JOIN pg_namespace tn  ON tn.oid = tc.relnamespace ), tstats AS ( SELECT relid            AS toast_oid, n_live_tup, n_dead_tup, last_autovacuum, last_vacuum, last_analyze, last_autoanalyze FROM pg_stat_all_tables ) SELECT t.schema_name, t.table_name, t.toast_schema, t.toast_table_name, (t.toast_table_bytes + t.toast_index_bytes)::bigint AS toast_total_bytes, t.toast_table_bytes::bigint                         AS toast_table_bytes, t.toast_index_bytes::bigint                         AS toast_index_bytes, s.n_live_tup::bigint                                AS toast_live_tuples, s.n_dead_tup::bigint                                AS toast_dead_tuples, COALESCE(s.last_autovacuum::text, 'never')  AS last_autovacuum, COALESCE(s.last_vacuum::text, 'never')      AS last_vacuum, COALESCE(s.last_analyze::text, 'never')     AS last_analyze, COALESCE(s.last_autoanalyze::text, 'never') AS last_autoanalyze FROM toast t LEFT JOIN tstats s USING (toast_oid) ORDER BY toast_total_bytes DESC NULLS LAST, t.schema_name, t.table_name",
        None,
    )
}
impl ToastStatsStmt {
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
    ) -> ToastStatsQuery<'c, 'a, 's, C, ToastStats, 0> {
        ToastStatsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<ToastStatsBorrowed, tokio_postgres::Error> {
                    Ok(ToastStatsBorrowed {
                        schema_name: row.try_get(0)?,
                        table_name: row.try_get(1)?,
                        toast_schema: row.try_get(2)?,
                        toast_table_name: row.try_get(3)?,
                        toast_total_bytes: row.try_get(4)?,
                        toast_table_bytes: row.try_get(5)?,
                        toast_index_bytes: row.try_get(6)?,
                        toast_live_tuples: row.try_get(7)?,
                        toast_dead_tuples: row.try_get(8)?,
                        last_autovacuum: row.try_get(9)?,
                        last_vacuum: row.try_get(10)?,
                        last_analyze: row.try_get(11)?,
                        last_autoanalyze: row.try_get(12)?,
                    })
                },
            mapper: |it| ToastStats::from(it),
        }
    }
}
pub struct TableBloatStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn table_bloat() -> TableBloatStmt {
    TableBloatStmt(
        "SELECT nsp.nspname::text AS schema, c.relname::text   AS table, 0::bigint         AS live_bytes, 0::bigint         AS dead_bytes, 0::double precision AS bloat_ratio FROM pg_class c JOIN pg_namespace nsp ON nsp.oid = c.relnamespace WHERE c.relkind = 'r' ORDER BY nsp.nspname, c.relname",
        None,
    )
}
impl TableBloatStmt {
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
    ) -> TableBloatQuery<'c, 'a, 's, C, TableBloat, 0> {
        TableBloatQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<TableBloatBorrowed, tokio_postgres::Error> {
                    Ok(TableBloatBorrowed {
                        schema: row.try_get(0)?,
                        table: row.try_get(1)?,
                        live_bytes: row.try_get(2)?,
                        dead_bytes: row.try_get(3)?,
                        bloat_ratio: row.try_get(4)?,
                    })
                },
            mapper: |it| TableBloat::from(it),
        }
    }
}
pub struct ConfigCheckStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn config_check() -> ConfigCheckStmt {
    ConfigCheckStmt(
        "SELECT name::text AS name, COALESCE(setting, '') AS current_value, COALESCE(unit, '') AS unit, COALESCE(source, '') AS source, pending_restart, COALESCE( CASE WHEN name IN ('shared_buffers','work_mem','maintenance_work_mem','effective_cache_size') THEN 'Memory' WHEN name IN ('wal_level','archive_mode','archive_command') THEN 'WAL' WHEN name IN ('checkpoint_timeout','checkpoint_completion_target') THEN 'Checkpoint' WHEN name IN ('autovacuum','autovacuum_vacuum_cost_delay','autovacuum_vacuum_scale_factor','autovacuum_analyze_scale_factor','autovacuum_naptime') THEN 'Autovacuum' WHEN name IN ('max_connections','superuser_reserved_connections','max_worker_processes','max_parallel_workers','max_parallel_workers_per_gather') THEN 'Connections' WHEN name IN ('shared_preload_libraries','track_io_timing','pg_stat_statements.track') THEN 'Extensions/Stats' WHEN name IN ('random_page_cost','seq_page_cost','effective_cache_size') THEN 'Planner' WHEN name IN ('log_min_duration_statement','log_checkpoints','log_autovacuum_min_duration') THEN 'Logging' ELSE 'Other' END::text, '') AS section, COALESCE( CASE WHEN name = 'autovacuum' AND setting = 'off' THEN 'Autovacuum disabled' WHEN name = 'statement_timeout' AND setting = '0' THEN 'No statement timeout' WHEN name = 'idle_in_transaction_session_timeout' AND setting = '0' THEN 'No idle-in-tx timeout' WHEN name = 'checkpoint_completion_target' AND (setting)::float < 0.5 THEN 'Low checkpoint completion target' WHEN name = 'synchronous_commit' AND setting = 'off' THEN 'Sync commit off (risk of data loss)' WHEN name = 'track_io_timing' AND setting = 'off' THEN 'track_io_timing off (reduced observability)' ELSE NULL END::text, '') AS note, COALESCE( CASE WHEN name = 'autovacuum' AND setting = 'off' THEN 'error' WHEN name IN ('statement_timeout','idle_in_transaction_session_timeout') AND setting = '0' THEN 'warn' WHEN name = 'synchronous_commit' AND setting = 'off' THEN 'warn' WHEN name = 'checkpoint_completion_target' AND (setting)::float < 0.5 THEN 'info' WHEN pending_restart THEN 'info' ELSE NULL END::text, '') AS severity FROM pg_settings ORDER BY section, name",
        None,
    )
}
impl ConfigCheckStmt {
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
    ) -> ConfigCheckQuery<'c, 'a, 's, C, ConfigCheck, 0> {
        ConfigCheckQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<ConfigCheckBorrowed, tokio_postgres::Error> {
                    Ok(ConfigCheckBorrowed {
                        name: row.try_get(0)?,
                        current_value: row.try_get(1)?,
                        unit: row.try_get(2)?,
                        source: row.try_get(3)?,
                        pending_restart: row.try_get(4)?,
                        section: row.try_get(5)?,
                        note: row.try_get(6)?,
                        severity: row.try_get(7)?,
                    })
                },
            mapper: |it| ConfigCheck::from(it),
        }
    }
}
pub struct SchemaBySizeStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn schema_by_size() -> SchemaBySizeStmt {
    SchemaBySizeStmt(
        "SELECT n.nspname::text AS schema_name, pg_size_pretty(SUM(pg_total_relation_size(c.oid))::bigint) AS total_size, SUM(pg_total_relation_size(c.oid))::bigint AS total_size_bytes FROM pg_namespace AS n JOIN pg_class AS c ON c.relnamespace = n.oid WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname NOT LIKE 'pg_toast%' AND c.relkind IN ('r','m','p','t','f') GROUP BY n.nspname ORDER BY total_size_bytes DESC",
        None,
    )
}
impl SchemaBySizeStmt {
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
    ) -> SchemaBySizeQuery<'c, 'a, 's, C, SchemaBySize, 0> {
        SchemaBySizeQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<SchemaBySizeBorrowed, tokio_postgres::Error> {
                    Ok(SchemaBySizeBorrowed {
                        schema_name: row.try_get(0)?,
                        total_size: row.try_get(1)?,
                        total_size_bytes: row.try_get(2)?,
                    })
                },
            mapper: |it| SchemaBySize::from(it),
        }
    }
}
