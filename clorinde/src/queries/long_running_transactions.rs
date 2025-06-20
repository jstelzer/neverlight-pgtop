// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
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
                name: "state",
                data_type: "String",
            },
            FieldMeta {
                name: "backend_xmin",
                data_type: "String",
            },
            FieldMeta {
                name: "xact_start",
                data_type: "String",
            },
        ];
        META
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct LongRunningTransactionsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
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
pub fn long_running_transactions() -> LongRunningTransactionsStmt {
    LongRunningTransactionsStmt(crate::client::async_::Stmt::new(
        "SELECT datname::text, pid, usename::text, state::text, backend_xmin::text, xact_start::text FROM pg_stat_activity WHERE backend_xmin IS NOT NULL ORDER BY age(backend_xmin) DESC",
    ))
}
pub struct LongRunningTransactionsStmt(crate::client::async_::Stmt);
impl LongRunningTransactionsStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> LongRunningTransactionsQuery<'c, 'a, 's, C, LongRunningTransactions, 0> {
        LongRunningTransactionsQuery {
            client,
            params: [],
            stmt: &mut self.0,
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
