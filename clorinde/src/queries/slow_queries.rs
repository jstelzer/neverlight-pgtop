// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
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
    pub fn field_metadata() -> &'static [FieldMeta] {
        static META: &[FieldMeta] = &[
            FieldMeta {
                name: "pid",
                data_type: "i32",
            },
            FieldMeta {
                name: "usename",
                data_type: "String",
            },
            FieldMeta {
                name: "datname",
                data_type: "String",
            },
            FieldMeta {
                name: "state",
                data_type: "String",
            },
            FieldMeta {
                name: "query_start",
                data_type: "String",
            },
            FieldMeta {
                name: "duration",
                data_type: "String",
            },
            FieldMeta {
                name: "query",
                data_type: "String",
            },
        ];
        META
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct SlowQueriesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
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
pub fn slow_queries() -> SlowQueriesStmt {
    SlowQueriesStmt(crate::client::async_::Stmt::new(
        "SELECT pid, usename::text, datname::text, state::text, query_start::text, (now() - query_start)::text AS duration, query::text FROM pg_stat_activity WHERE state = 'active' ORDER BY duration DESC LIMIT 10",
    ))
}
pub struct SlowQueriesStmt(crate::client::async_::Stmt);
impl SlowQueriesStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> SlowQueriesQuery<'c, 'a, 's, C, SlowQueries, 0> {
        SlowQueriesQuery {
            client,
            params: [],
            stmt: &mut self.0,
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
