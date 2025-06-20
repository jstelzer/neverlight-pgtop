// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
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
    pub fn field_metadata() -> &'static [FieldMeta] {
        static META: &[FieldMeta] = &[
            FieldMeta {
                name: "pid",
                data_type: "i32",
            },
            FieldMeta {
                name: "age",
                data_type: "String",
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
                name: "mode",
                data_type: "String",
            },
            FieldMeta {
                name: "locktype",
                data_type: "String",
            },
            FieldMeta {
                name: "granted",
                data_type: "bool",
            },
        ];
        META
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct LockInfoQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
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
pub fn lock_info() -> LockInfoStmt {
    LockInfoStmt(crate::client::async_::Stmt::new(
        "SELECT S.pid, age(clock_timestamp(), query_start)::text AS age, usename::text, query::text, L.mode, L.locktype, L.granted FROM pg_stat_activity S INNER JOIN pg_locks L ON S.pid = L.pid ORDER BY L.granted, L.pid DESC",
    ))
}
pub struct LockInfoStmt(crate::client::async_::Stmt);
impl LockInfoStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> LockInfoQuery<'c, 'a, 's, C, LockInfo, 0> {
        LockInfoQuery {
            client,
            params: [],
            stmt: &mut self.0,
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
