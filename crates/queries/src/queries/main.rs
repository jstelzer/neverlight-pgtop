// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct LockInfo {
    pub pid: i32,
    pub age: String,
    pub usename: String,
    pub query: String,
    pub mode: String,
    pub locktype: String,
    pub granted: bool,
}
pub struct LockInfoBorrowed<'a> {
    pub pid: i32,
    pub age: &'a str,
    pub usename: &'a str,
    pub query: &'a str,
    pub mode: &'a str,
    pub locktype: &'a str,
    pub granted: bool,
}
impl<'a> From<LockInfoBorrowed<'a>> for LockInfo {
    fn from(
        LockInfoBorrowed {
            pid,
            age,
            usename,
            query,
            mode,
            locktype,
            granted,
        }: LockInfoBorrowed<'a>,
    ) -> Self {
        Self {
            pid,
            age: age.into(),
            usename: usename.into(),
            query: query.into(),
            mode: mode.into(),
            locktype: locktype.into(),
            granted,
        }
    }
}
impl LockInfo {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "age",
                rust_type: "String",
                pg_type: "pg_catalog.text",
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
                name: "mode",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "locktype",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "granted",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct LockInfoQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<LockInfoBorrowed, tokio_postgres::Error>,
    mapper: fn(LockInfoBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> LockInfoQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(LockInfoBorrowed) -> R) -> LockInfoQuery<'c, 'a, 's, C, R, N> {
        LockInfoQuery {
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
pub struct LockInfoStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn lock_info() -> LockInfoStmt {
    LockInfoStmt(
        "SELECT S.pid, COALESCE(age(clock_timestamp(), query_start)::text, '') AS age, COALESCE(usename::text, '') AS usename, COALESCE(query::text, '') AS query, L.mode, L.locktype, L.granted FROM pg_stat_activity S INNER JOIN pg_locks L ON S.pid = L.pid ORDER BY L.granted, L.pid DESC",
        None,
    )
}
impl LockInfoStmt {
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
    ) -> LockInfoQuery<'c, 'a, 's, C, LockInfo, 0> {
        LockInfoQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<LockInfoBorrowed, tokio_postgres::Error> {
                    Ok(LockInfoBorrowed {
                        pid: row.try_get(0)?,
                        age: row.try_get(1)?,
                        usename: row.try_get(2)?,
                        query: row.try_get(3)?,
                        mode: row.try_get(4)?,
                        locktype: row.try_get(5)?,
                        granted: row.try_get(6)?,
                    })
                },
            mapper: |it| LockInfo::from(it),
        }
    }
}
