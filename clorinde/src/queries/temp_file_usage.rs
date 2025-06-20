// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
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
    pub fn field_metadata() -> &'static [FieldMeta] {
        static META: &[FieldMeta] = &[
            FieldMeta {
                name: "datname",
                data_type: "String",
            },
            FieldMeta {
                name: "pid",
                data_type: "i32",
            },
            FieldMeta {
                name: "usename",
                data_type: "String",
            },
            FieldMeta {
                name: "query",
                data_type: "String",
            },
            FieldMeta {
                name: "temp_files",
                data_type: "i64",
            },
            FieldMeta {
                name: "temp_bytes",
                data_type: "i64",
            },
        ];
        META
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct TempFileUsageQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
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
            stmt: self.stmt,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let stmt = self.stmt.prepare(self.client).await?;
        let row = self.client.query_one(stmt, &self.params).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let stmt = self.stmt.prepare(self.client).await?;
        Ok(self
            .client
            .query_opt(stmt, &self.params)
            .await?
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
        let stmt = self.stmt.prepare(self.client).await?;
        let it = self
            .client
            .query_raw(stmt, crate::slice_iter(&self.params))
            .await?
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(it)
    }
}
pub fn temp_file_usage() -> TempFileUsageStmt {
    TempFileUsageStmt(crate::client::async_::Stmt::new(
        "SELECT pg_stat_database.datname::text, pid, usename::text, query::text, temp_files, temp_bytes FROM pg_stat_activity JOIN pg_stat_database ON pg_stat_activity.datid = pg_stat_database.datid WHERE temp_files > 0 OR temp_bytes > 0 ORDER BY temp_bytes DESC LIMIT 10",
    ))
}
pub struct TempFileUsageStmt(crate::client::async_::Stmt);
impl TempFileUsageStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> TempFileUsageQuery<'c, 'a, 's, C, TempFileUsage, 0> {
        TempFileUsageQuery {
            client,
            params: [],
            stmt: &mut self.0,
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
