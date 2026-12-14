// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct InvalidIndexes {
    pub index: String,
    pub on_table: String,
    pub size_bytes: i64,
    pub size: String,
    pub maintained: bool,
    pub building: String,
    pub definition: String,
}
pub struct InvalidIndexesBorrowed<'a> {
    pub index: &'a str,
    pub on_table: &'a str,
    pub size_bytes: i64,
    pub size: &'a str,
    pub maintained: bool,
    pub building: &'a str,
    pub definition: &'a str,
}
impl<'a> From<InvalidIndexesBorrowed<'a>> for InvalidIndexes {
    fn from(
        InvalidIndexesBorrowed {
            index,
            on_table,
            size_bytes,
            size,
            maintained,
            building,
            definition,
        }: InvalidIndexesBorrowed<'a>,
    ) -> Self {
        Self {
            index: index.into(),
            on_table: on_table.into(),
            size_bytes,
            size: size.into(),
            maintained,
            building: building.into(),
            definition: definition.into(),
        }
    }
}
impl InvalidIndexes {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "index",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "on_table",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "size_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "size",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "maintained",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "building",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "definition",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UnusedIndexes {
    pub index: String,
    pub on_table: String,
    pub size_bytes: i64,
    pub size: String,
    pub stats_since_reset: String,
    pub definition: String,
}
pub struct UnusedIndexesBorrowed<'a> {
    pub index: &'a str,
    pub on_table: &'a str,
    pub size_bytes: i64,
    pub size: &'a str,
    pub stats_since_reset: &'a str,
    pub definition: &'a str,
}
impl<'a> From<UnusedIndexesBorrowed<'a>> for UnusedIndexes {
    fn from(
        UnusedIndexesBorrowed {
            index,
            on_table,
            size_bytes,
            size,
            stats_since_reset,
            definition,
        }: UnusedIndexesBorrowed<'a>,
    ) -> Self {
        Self {
            index: index.into(),
            on_table: on_table.into(),
            size_bytes,
            size: size.into(),
            stats_since_reset: stats_since_reset.into(),
            definition: definition.into(),
        }
    }
}
impl UnusedIndexes {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "index",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "on_table",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "size_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "size",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "stats_since_reset",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "definition",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SequencesNearLimit {
    pub sequence: String,
    pub feeds: String,
    pub limited_by: String,
    pub last_value: i64,
    pub limit_value: i64,
    pub pct_used: f64,
}
pub struct SequencesNearLimitBorrowed<'a> {
    pub sequence: &'a str,
    pub feeds: &'a str,
    pub limited_by: &'a str,
    pub last_value: i64,
    pub limit_value: i64,
    pub pct_used: f64,
}
impl<'a> From<SequencesNearLimitBorrowed<'a>> for SequencesNearLimit {
    fn from(
        SequencesNearLimitBorrowed {
            sequence,
            feeds,
            limited_by,
            last_value,
            limit_value,
            pct_used,
        }: SequencesNearLimitBorrowed<'a>,
    ) -> Self {
        Self {
            sequence: sequence.into(),
            feeds: feeds.into(),
            limited_by: limited_by.into(),
            last_value,
            limit_value,
            pct_used,
        }
    }
}
impl SequencesNearLimit {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "sequence",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "feeds",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "limited_by",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "last_value",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "limit_value",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "pct_used",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct VacuumOverdue {
    pub table_name: String,
    pub autovacuum: bool,
    pub dead_tuples: i64,
    pub dead_threshold: i64,
    pub inserted_since_vacuum: i64,
    pub insert_threshold: i64,
    pub since_autovacuum: String,
    pub since_vacuum: String,
}
pub struct VacuumOverdueBorrowed<'a> {
    pub table_name: &'a str,
    pub autovacuum: bool,
    pub dead_tuples: i64,
    pub dead_threshold: i64,
    pub inserted_since_vacuum: i64,
    pub insert_threshold: i64,
    pub since_autovacuum: &'a str,
    pub since_vacuum: &'a str,
}
impl<'a> From<VacuumOverdueBorrowed<'a>> for VacuumOverdue {
    fn from(
        VacuumOverdueBorrowed {
            table_name,
            autovacuum,
            dead_tuples,
            dead_threshold,
            inserted_since_vacuum,
            insert_threshold,
            since_autovacuum,
            since_vacuum,
        }: VacuumOverdueBorrowed<'a>,
    ) -> Self {
        Self {
            table_name: table_name.into(),
            autovacuum,
            dead_tuples,
            dead_threshold,
            inserted_since_vacuum,
            insert_threshold,
            since_autovacuum: since_autovacuum.into(),
            since_vacuum: since_vacuum.into(),
        }
    }
}
impl VacuumOverdue {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "autovacuum",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "dead_tuples",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "dead_threshold",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "inserted_since_vacuum",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "insert_threshold",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "since_autovacuum",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "since_vacuum",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct ConfigFileAccess {
    pub file_settings: bool,
    pub hba: bool,
    pub ident: bool,
}
impl ConfigFileAccess {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "file_settings",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "hba",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "ident",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SettingProblem {
    pub kind: String,
    pub name: String,
    pub current_value: String,
    pub detail: String,
}
pub struct SettingProblemBorrowed<'a> {
    pub kind: &'a str,
    pub name: &'a str,
    pub current_value: &'a str,
    pub detail: &'a str,
}
impl<'a> From<SettingProblemBorrowed<'a>> for SettingProblem {
    fn from(
        SettingProblemBorrowed {
            kind,
            name,
            current_value,
            detail,
        }: SettingProblemBorrowed<'a>,
    ) -> Self {
        Self {
            kind: kind.into(),
            name: name.into(),
            current_value: current_value.into(),
            detail: detail.into(),
        }
    }
}
impl SettingProblem {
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
                name: "current_value",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "detail",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct InvalidIndexesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<InvalidIndexesBorrowed, tokio_postgres::Error>,
    mapper: fn(InvalidIndexesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> InvalidIndexesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(InvalidIndexesBorrowed) -> R,
    ) -> InvalidIndexesQuery<'c, 'a, 's, C, R, N> {
        InvalidIndexesQuery {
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
pub struct UnusedIndexesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UnusedIndexesBorrowed, tokio_postgres::Error>,
    mapper: fn(UnusedIndexesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UnusedIndexesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UnusedIndexesBorrowed) -> R,
    ) -> UnusedIndexesQuery<'c, 'a, 's, C, R, N> {
        UnusedIndexesQuery {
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
pub struct SequencesNearLimitQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<SequencesNearLimitBorrowed, tokio_postgres::Error>,
    mapper: fn(SequencesNearLimitBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SequencesNearLimitQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SequencesNearLimitBorrowed) -> R,
    ) -> SequencesNearLimitQuery<'c, 'a, 's, C, R, N> {
        SequencesNearLimitQuery {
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
pub struct VacuumOverdueQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<VacuumOverdueBorrowed, tokio_postgres::Error>,
    mapper: fn(VacuumOverdueBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> VacuumOverdueQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(VacuumOverdueBorrowed) -> R,
    ) -> VacuumOverdueQuery<'c, 'a, 's, C, R, N> {
        VacuumOverdueQuery {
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
pub struct ConfigFileAccessQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ConfigFileAccess, tokio_postgres::Error>,
    mapper: fn(ConfigFileAccess) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ConfigFileAccessQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ConfigFileAccess) -> R,
    ) -> ConfigFileAccessQuery<'c, 'a, 's, C, R, N> {
        ConfigFileAccessQuery {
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
pub struct SettingProblemQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<SettingProblemBorrowed, tokio_postgres::Error>,
    mapper: fn(SettingProblemBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SettingProblemQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SettingProblemBorrowed) -> R,
    ) -> SettingProblemQuery<'c, 'a, 's, C, R, N> {
        SettingProblemQuery {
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
pub struct InvalidIndexesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn invalid_indexes() -> InvalidIndexesStmt {
    InvalidIndexesStmt(
        "SELECT (n.nspname || '.' || ci.relname)::text AS index, (n.nspname || '.' || ct.relname)::text AS on_table, pg_relation_size(i.indexrelid) AS size_bytes, pg_size_pretty(pg_relation_size(i.indexrelid)) AS size, i.indisready AS maintained, COALESCE((SELECT p.phase FROM pg_stat_progress_create_index p WHERE p.index_relid = i.indexrelid LIMIT 1), '') AS building, left(pg_get_indexdef(i.indexrelid), 200) AS definition FROM pg_index i JOIN pg_class ci ON ci.oid = i.indexrelid JOIN pg_class ct ON ct.oid = i.indrelid JOIN pg_namespace n ON n.oid = ci.relnamespace WHERE NOT i.indisvalid ORDER BY size_bytes DESC, index LIMIT 50",
        None,
    )
}
impl InvalidIndexesStmt {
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
    ) -> InvalidIndexesQuery<'c, 'a, 's, C, InvalidIndexes, 0> {
        InvalidIndexesQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<InvalidIndexesBorrowed, tokio_postgres::Error> {
                Ok(InvalidIndexesBorrowed {
                    index: row.try_get(0)?,
                    on_table: row.try_get(1)?,
                    size_bytes: row.try_get(2)?,
                    size: row.try_get(3)?,
                    maintained: row.try_get(4)?,
                    building: row.try_get(5)?,
                    definition: row.try_get(6)?,
                })
            },
            mapper: |it| InvalidIndexes::from(it),
        }
    }
}
pub struct UnusedIndexesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn unused_indexes() -> UnusedIndexesStmt {
    UnusedIndexesStmt(
        "SELECT (s.schemaname || '.' || s.indexrelname)::text AS index, (s.schemaname || '.' || s.relname)::text AS on_table, pg_relation_size(s.indexrelid) AS size_bytes, pg_size_pretty(pg_relation_size(s.indexrelid)) AS size, COALESCE((SELECT (now() - stats_reset)::text FROM pg_stat_database WHERE datname = current_database()), '') AS stats_since_reset, left(pg_get_indexdef(s.indexrelid), 200) AS definition FROM pg_stat_user_indexes s JOIN pg_index i ON i.indexrelid = s.indexrelid WHERE s.idx_scan = 0 AND i.indisvalid AND NOT i.indisunique AND NOT EXISTS (SELECT 1 FROM pg_constraint c WHERE c.conindid = s.indexrelid) ORDER BY size_bytes DESC, index LIMIT 50",
        None,
    )
}
impl UnusedIndexesStmt {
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
    ) -> UnusedIndexesQuery<'c, 'a, 's, C, UnusedIndexes, 0> {
        UnusedIndexesQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UnusedIndexesBorrowed, tokio_postgres::Error> {
                    Ok(UnusedIndexesBorrowed {
                        index: row.try_get(0)?,
                        on_table: row.try_get(1)?,
                        size_bytes: row.try_get(2)?,
                        size: row.try_get(3)?,
                        stats_since_reset: row.try_get(4)?,
                        definition: row.try_get(5)?,
                    })
                },
            mapper: |it| UnusedIndexes::from(it),
        }
    }
}
pub struct SequencesNearLimitStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn sequences_near_limit() -> SequencesNearLimitStmt {
    SequencesNearLimitStmt(
        "WITH seqs AS ( SELECT s.schemaname, s.sequencename, s.last_value, s.increment_by, s.max_value, s.min_value, col.attname, col.relname AS table_name, col.atttypid FROM pg_sequences s JOIN pg_namespace n ON n.nspname = s.schemaname JOIN pg_class c ON c.relname = s.sequencename AND c.relnamespace = n.oid LEFT JOIN LATERAL ( SELECT a.attname, t.relname, a.atttypid FROM pg_depend d JOIN pg_class t ON t.oid = d.refobjid JOIN pg_attribute a ON a.attrelid = d.refobjid AND a.attnum = d.refobjsubid WHERE d.classid = 'pg_class'::regclass AND d.objid = c.oid AND d.refclassid = 'pg_class'::regclass AND d.deptype IN ('a', 'i') LIMIT 1 ) col ON true WHERE s.last_value IS NOT NULL ), limits AS ( SELECT *, CASE WHEN increment_by > 0 THEN least(max_value, CASE atttypid WHEN 'int2'::regtype THEN 32767 WHEN 'int4'::regtype THEN 2147483647 ELSE max_value END) ELSE greatest(min_value, CASE atttypid WHEN 'int2'::regtype THEN -32768 WHEN 'int4'::regtype THEN -2147483648 ELSE min_value END) END AS limit_value FROM seqs ) SELECT (schemaname || '.' || sequencename)::text AS sequence, COALESCE(table_name || '.' || attname, '') AS feeds, CASE WHEN limit_value IN (max_value, min_value) THEN 'sequence' ELSE format_type(atttypid, NULL) || ' column' END AS limited_by, last_value, limit_value, round((100 * last_value::numeric / limit_value), 1)::float8 AS pct_used FROM limits WHERE last_value::numeric / limit_value >= 0.5 ORDER BY pct_used DESC, sequence LIMIT 50",
        None,
    )
}
impl SequencesNearLimitStmt {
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
    ) -> SequencesNearLimitQuery<'c, 'a, 's, C, SequencesNearLimit, 0> {
        SequencesNearLimitQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<SequencesNearLimitBorrowed, tokio_postgres::Error> {
                Ok(SequencesNearLimitBorrowed {
                    sequence: row.try_get(0)?,
                    feeds: row.try_get(1)?,
                    limited_by: row.try_get(2)?,
                    last_value: row.try_get(3)?,
                    limit_value: row.try_get(4)?,
                    pct_used: row.try_get(5)?,
                })
            },
            mapper: |it| SequencesNearLimit::from(it),
        }
    }
}
pub struct VacuumOverdueStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn vacuum_overdue() -> VacuumOverdueStmt {
    VacuumOverdueStmt(
        "WITH t AS ( SELECT s.relid, s.schemaname, s.relname, s.n_dead_tup, s.n_ins_since_vacuum, s.last_autovacuum, s.last_vacuum, greatest(c.reltuples, 0) AS reltuples, (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_enabled') AS opt_enabled, (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_vacuum_threshold') AS opt_threshold, (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_vacuum_scale_factor') AS opt_scale, (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_vacuum_insert_threshold') AS opt_ins_threshold, (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_vacuum_insert_scale_factor') AS opt_ins_scale FROM pg_stat_user_tables s JOIN pg_class c ON c.oid = s.relid ), thresholds AS ( SELECT *, COALESCE(opt_enabled::bool, true) AND current_setting('autovacuum')::bool AS autovacuum, least( COALESCE(opt_threshold, current_setting('autovacuum_vacuum_threshold'))::float8 + COALESCE(opt_scale, current_setting('autovacuum_vacuum_scale_factor'))::float8 * reltuples, COALESCE(NULLIF(current_setting('autovacuum_vacuum_max_threshold', true), '-1')::float8, 'Infinity'::float8) ) AS dead_threshold, COALESCE(opt_ins_threshold, current_setting('autovacuum_vacuum_insert_threshold'))::float8 AS ins_base FROM t ), judged AS ( SELECT *, CASE WHEN ins_base < 0 THEN NULL ELSE ins_base + COALESCE(opt_ins_scale, current_setting('autovacuum_vacuum_insert_scale_factor'))::float8 * reltuples END AS ins_threshold FROM thresholds ) SELECT (schemaname || '.' || relname)::text AS table_name, autovacuum, n_dead_tup AS dead_tuples, round(dead_threshold)::bigint AS dead_threshold, n_ins_since_vacuum AS inserted_since_vacuum, COALESCE(round(ins_threshold)::bigint, -1) AS insert_threshold, COALESCE((now() - last_autovacuum)::text, 'never') AS since_autovacuum, COALESCE((now() - last_vacuum)::text, 'never') AS since_vacuum FROM judged WHERE n_dead_tup > dead_threshold OR (ins_threshold IS NOT NULL AND n_ins_since_vacuum > ins_threshold) ORDER BY n_dead_tup / greatest(dead_threshold, 1) DESC, table_name LIMIT 50",
        None,
    )
}
impl VacuumOverdueStmt {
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
    ) -> VacuumOverdueQuery<'c, 'a, 's, C, VacuumOverdue, 0> {
        VacuumOverdueQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<VacuumOverdueBorrowed, tokio_postgres::Error> {
                    Ok(VacuumOverdueBorrowed {
                        table_name: row.try_get(0)?,
                        autovacuum: row.try_get(1)?,
                        dead_tuples: row.try_get(2)?,
                        dead_threshold: row.try_get(3)?,
                        inserted_since_vacuum: row.try_get(4)?,
                        insert_threshold: row.try_get(5)?,
                        since_autovacuum: row.try_get(6)?,
                        since_vacuum: row.try_get(7)?,
                    })
                },
            mapper: |it| VacuumOverdue::from(it),
        }
    }
}
pub struct ConfigFileAccessStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn config_file_access() -> ConfigFileAccessStmt {
    ConfigFileAccessStmt(
        "SELECT has_function_privilege('pg_show_all_file_settings()', 'execute') AS file_settings, has_function_privilege('pg_hba_file_rules()', 'execute') AS hba, has_function_privilege('pg_ident_file_mappings()', 'execute') AS ident",
        None,
    )
}
impl ConfigFileAccessStmt {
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
    ) -> ConfigFileAccessQuery<'c, 'a, 's, C, ConfigFileAccess, 0> {
        ConfigFileAccessQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<ConfigFileAccess, tokio_postgres::Error> {
                    Ok(ConfigFileAccess {
                        file_settings: row.try_get(0)?,
                        hba: row.try_get(1)?,
                        ident: row.try_get(2)?,
                    })
                },
            mapper: |it| ConfigFileAccess::from(it),
        }
    }
}
pub struct SettingsPendingRestartStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn settings_pending_restart() -> SettingsPendingRestartStmt {
    SettingsPendingRestartStmt(
        "SELECT 'pending restart' AS kind, name::text AS name, (setting || COALESCE(' ' || unit, ''))::text AS current_value, '' AS detail FROM pg_settings WHERE pending_restart ORDER BY name",
        None,
    )
}
impl SettingsPendingRestartStmt {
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
    ) -> SettingProblemQuery<'c, 'a, 's, C, SettingProblem, 0> {
        SettingProblemQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<SettingProblemBorrowed, tokio_postgres::Error> {
                Ok(SettingProblemBorrowed {
                    kind: row.try_get(0)?,
                    name: row.try_get(1)?,
                    current_value: row.try_get(2)?,
                    detail: row.try_get(3)?,
                })
            },
            mapper: |it| SettingProblem::from(it),
        }
    }
}
pub struct FileSettingsProblemsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn file_settings_problems() -> FileSettingsProblemsStmt {
    FileSettingsProblemsStmt(
        "SELECT CASE WHEN s.pending_restart THEN 'pending restart' ELSE 'rejected setting' END AS kind, f.name, COALESCE(s.setting || COALESCE(' ' || s.unit, ''), '')::text AS current_value, concat_ws(' ', 'file: ' || f.setting, f.error, '(' || f.sourcefile || ':' || f.sourceline || ')') AS detail FROM pg_show_all_file_settings() f LEFT JOIN pg_settings s ON s.name = f.name WHERE f.error IS NOT NULL ORDER BY kind, f.name LIMIT 100",
        None,
    )
}
impl FileSettingsProblemsStmt {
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
    ) -> SettingProblemQuery<'c, 'a, 's, C, SettingProblem, 0> {
        SettingProblemQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<SettingProblemBorrowed, tokio_postgres::Error> {
                Ok(SettingProblemBorrowed {
                    kind: row.try_get(0)?,
                    name: row.try_get(1)?,
                    current_value: row.try_get(2)?,
                    detail: row.try_get(3)?,
                })
            },
            mapper: |it| SettingProblem::from(it),
        }
    }
}
pub struct HbaFileProblemsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hba_file_problems() -> HbaFileProblemsStmt {
    HbaFileProblemsStmt(
        "SELECT 'pg_hba.conf' AS kind, ('line ' || line_number)::text AS name, '' AS current_value, COALESCE(error, '') AS detail FROM pg_hba_file_rules() WHERE error IS NOT NULL ORDER BY line_number LIMIT 100",
        None,
    )
}
impl HbaFileProblemsStmt {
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
    ) -> SettingProblemQuery<'c, 'a, 's, C, SettingProblem, 0> {
        SettingProblemQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<SettingProblemBorrowed, tokio_postgres::Error> {
                Ok(SettingProblemBorrowed {
                    kind: row.try_get(0)?,
                    name: row.try_get(1)?,
                    current_value: row.try_get(2)?,
                    detail: row.try_get(3)?,
                })
            },
            mapper: |it| SettingProblem::from(it),
        }
    }
}
pub struct IdentFileProblemsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn ident_file_problems() -> IdentFileProblemsStmt {
    IdentFileProblemsStmt(
        "SELECT 'pg_ident.conf' AS kind, ('line ' || line_number)::text AS name, '' AS current_value, COALESCE(error, '') AS detail FROM pg_ident_file_mappings() WHERE error IS NOT NULL ORDER BY line_number LIMIT 100",
        None,
    )
}
impl IdentFileProblemsStmt {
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
    ) -> SettingProblemQuery<'c, 'a, 's, C, SettingProblem, 0> {
        SettingProblemQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<SettingProblemBorrowed, tokio_postgres::Error> {
                Ok(SettingProblemBorrowed {
                    kind: row.try_get(0)?,
                    name: row.try_get(1)?,
                    current_value: row.try_get(2)?,
                    detail: row.try_get(3)?,
                })
            },
            mapper: |it| SettingProblem::from(it),
        }
    }
}
