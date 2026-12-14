// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct LargestTables {
    pub schema: String,
    pub table: String,
    pub total_bytes: i64,
    pub table_bytes: i64,
    pub index_bytes: i64,
    pub toast_bytes: i64,
}
pub struct LargestTablesBorrowed<'a> {
    pub schema: &'a str,
    pub table: &'a str,
    pub total_bytes: i64,
    pub table_bytes: i64,
    pub index_bytes: i64,
    pub toast_bytes: i64,
}
impl<'a> From<LargestTablesBorrowed<'a>> for LargestTables {
    fn from(
        LargestTablesBorrowed {
            schema,
            table,
            total_bytes,
            table_bytes,
            index_bytes,
            toast_bytes,
        }: LargestTablesBorrowed<'a>,
    ) -> Self {
        Self {
            schema: schema.into(),
            table: table.into(),
            total_bytes,
            table_bytes,
            index_bytes,
            toast_bytes,
        }
    }
}
impl LargestTables {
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
                name: "total_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "table_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "index_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "toast_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct LargestIndexes {
    pub schema: String,
    pub index_name: String,
    pub index_bytes: i64,
    pub on_relation: String,
}
pub struct LargestIndexesBorrowed<'a> {
    pub schema: &'a str,
    pub index_name: &'a str,
    pub index_bytes: i64,
    pub on_relation: &'a str,
}
impl<'a> From<LargestIndexesBorrowed<'a>> for LargestIndexes {
    fn from(
        LargestIndexesBorrowed {
            schema,
            index_name,
            index_bytes,
            on_relation,
        }: LargestIndexesBorrowed<'a>,
    ) -> Self {
        Self {
            schema: schema.into(),
            index_name: index_name.into(),
            index_bytes,
            on_relation: on_relation.into(),
        }
    }
}
impl LargestIndexes {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "schema",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "index_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "index_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "on_relation",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct LargestTablesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<LargestTablesBorrowed, tokio_postgres::Error>,
    mapper: fn(LargestTablesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> LargestTablesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(LargestTablesBorrowed) -> R,
    ) -> LargestTablesQuery<'c, 'a, 's, C, R, N> {
        LargestTablesQuery {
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
pub struct LargestIndexesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<LargestIndexesBorrowed, tokio_postgres::Error>,
    mapper: fn(LargestIndexesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> LargestIndexesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(LargestIndexesBorrowed) -> R,
    ) -> LargestIndexesQuery<'c, 'a, 's, C, R, N> {
        LargestIndexesQuery {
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
pub struct LargestTablesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn largest_tables() -> LargestTablesStmt {
    LargestTablesStmt(
        "SELECT n.nspname::text AS schema, c.relname::text AS table, pg_total_relation_size(c.oid)::bigint AS total_bytes, pg_relation_size(c.oid)::bigint       AS table_bytes, pg_indexes_size(c.oid)::bigint        AS index_bytes, COALESCE(pg_total_relation_size(c.reltoastrelid),0)::bigint AS toast_bytes FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind IN ('r','m','p') AND n.nspname NOT IN ('pg_catalog','information_schema') ORDER BY total_bytes DESC LIMIT 50",
        None,
    )
}
impl LargestTablesStmt {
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
    ) -> LargestTablesQuery<'c, 'a, 's, C, LargestTables, 0> {
        LargestTablesQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<LargestTablesBorrowed, tokio_postgres::Error> {
                    Ok(LargestTablesBorrowed {
                        schema: row.try_get(0)?,
                        table: row.try_get(1)?,
                        total_bytes: row.try_get(2)?,
                        table_bytes: row.try_get(3)?,
                        index_bytes: row.try_get(4)?,
                        toast_bytes: row.try_get(5)?,
                    })
                },
            mapper: |it| LargestTables::from(it),
        }
    }
}
pub struct LargestIndexesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn largest_indexes() -> LargestIndexesStmt {
    LargestIndexesStmt(
        "SELECT n.nspname::text AS schema, c.relname::text AS index_name, pg_relation_size(c.oid)::bigint AS index_bytes, obj.relname::text AS on_relation FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace JOIN pg_index i     ON i.indexrelid = c.oid JOIN pg_class obj   ON obj.oid = i.indrelid WHERE c.relkind = 'i' ORDER BY index_bytes DESC LIMIT 50",
        None,
    )
}
impl LargestIndexesStmt {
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
    ) -> LargestIndexesQuery<'c, 'a, 's, C, LargestIndexes, 0> {
        LargestIndexesQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<LargestIndexesBorrowed, tokio_postgres::Error> {
                Ok(LargestIndexesBorrowed {
                    schema: row.try_get(0)?,
                    index_name: row.try_get(1)?,
                    index_bytes: row.try_get(2)?,
                    on_relation: row.try_get(3)?,
                })
            },
            mapper: |it| LargestIndexes::from(it),
        }
    }
}
