// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
#[derive(Debug, Clone, PartialEq)]
pub struct IdleInTransaction {
    pub datname: String,
    pub pid: i32,
    pub usename: String,
    pub application_name: String,
    pub client_addr: String,
    pub state: String,
    pub xact_start: String,
    pub query: String,
}
pub struct IdleInTransactionBorrowed<'a> {
    pub datname: &'a str,
    pub pid: i32,
    pub usename: &'a str,
    pub application_name: &'a str,
    pub client_addr: &'a str,
    pub state: &'a str,
    pub xact_start: &'a str,
    pub query: &'a str,
}
impl<'a> From<IdleInTransactionBorrowed<'a>> for IdleInTransaction {
    fn from(
        IdleInTransactionBorrowed {
            datname,
            pid,
            usename,
            application_name,
            client_addr,
            state,
            xact_start,
            query,
        }: IdleInTransactionBorrowed<'a>,
    ) -> Self {
        Self {
            datname: datname.into(),
            pid,
            usename: usename.into(),
            application_name: application_name.into(),
            client_addr: client_addr.into(),
            state: state.into(),
            xact_start: xact_start.into(),
            query: query.into(),
        }
    }
}
impl IdleInTransaction {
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
                name: "application_name",
                data_type: "String",
            },
            FieldMeta {
                name: "client_addr",
                data_type: "String",
            },
            FieldMeta {
                name: "state",
                data_type: "String",
            },
            FieldMeta {
                name: "xact_start",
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
pub struct IdleInTransactionQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
    extractor: fn(&tokio_postgres::Row) -> Result<IdleInTransactionBorrowed, tokio_postgres::Error>,
    mapper: fn(IdleInTransactionBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> IdleInTransactionQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(IdleInTransactionBorrowed) -> R,
    ) -> IdleInTransactionQuery<'c, 'a, 's, C, R, N> {
        IdleInTransactionQuery {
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
pub fn idle_in_transaction() -> IdleInTransactionStmt {
    IdleInTransactionStmt(crate::client::async_::Stmt::new(
        "SELECT datname::text, pid, usename::text, application_name::text, client_addr::text, state::text, xact_start::text, query::text FROM pg_stat_activity WHERE state = 'idle in transaction' ORDER BY xact_start DESC",
    ))
}
pub struct IdleInTransactionStmt(crate::client::async_::Stmt);
impl IdleInTransactionStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> IdleInTransactionQuery<'c, 'a, 's, C, IdleInTransaction, 0> {
        IdleInTransactionQuery {
            client,
            params: [],
            stmt: &mut self.0,
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<IdleInTransactionBorrowed, tokio_postgres::Error> {
                Ok(IdleInTransactionBorrowed {
                    datname: row.try_get(0)?,
                    pid: row.try_get(1)?,
                    usename: row.try_get(2)?,
                    application_name: row.try_get(3)?,
                    client_addr: row.try_get(4)?,
                    state: row.try_get(5)?,
                    xact_start: row.try_get(6)?,
                    query: row.try_get(7)?,
                })
            },
            mapper: |it| IdleInTransaction::from(it),
        }
    }
}
