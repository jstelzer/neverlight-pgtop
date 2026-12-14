// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct BlockingChains {
    pub waiting_pid: i32,
    pub waiting_user: String,
    pub waiting_db: String,
    pub waiting_mode: String,
    pub blocking_pid: i32,
    pub blocking_user: String,
    pub blocking_mode: String,
    pub blocking_query: String,
}
pub struct BlockingChainsBorrowed<'a> {
    pub waiting_pid: i32,
    pub waiting_user: &'a str,
    pub waiting_db: &'a str,
    pub waiting_mode: &'a str,
    pub blocking_pid: i32,
    pub blocking_user: &'a str,
    pub blocking_mode: &'a str,
    pub blocking_query: &'a str,
}
impl<'a> From<BlockingChainsBorrowed<'a>> for BlockingChains {
    fn from(
        BlockingChainsBorrowed {
            waiting_pid,
            waiting_user,
            waiting_db,
            waiting_mode,
            blocking_pid,
            blocking_user,
            blocking_mode,
            blocking_query,
        }: BlockingChainsBorrowed<'a>,
    ) -> Self {
        Self {
            waiting_pid,
            waiting_user: waiting_user.into(),
            waiting_db: waiting_db.into(),
            waiting_mode: waiting_mode.into(),
            blocking_pid,
            blocking_user: blocking_user.into(),
            blocking_mode: blocking_mode.into(),
            blocking_query: blocking_query.into(),
        }
    }
}
impl BlockingChains {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "waiting_pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "waiting_user",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "waiting_db",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "waiting_mode",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "blocking_pid",
                rust_type: "i32",
                pg_type: "pg_catalog.int4",
            },
            FieldMetadata {
                name: "blocking_user",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "blocking_mode",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "blocking_query",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct BlockingChainsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<BlockingChainsBorrowed, tokio_postgres::Error>,
    mapper: fn(BlockingChainsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> BlockingChainsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(BlockingChainsBorrowed) -> R,
    ) -> BlockingChainsQuery<'c, 'a, 's, C, R, N> {
        BlockingChainsQuery {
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
pub struct BlockingChainsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn blocking_chains() -> BlockingChainsStmt {
    BlockingChainsStmt(
        "WITH locks AS ( SELECT a.pid, COALESCE(a.usename::text, '') AS usename, COALESCE(a.datname::text, '') AS datname, COALESCE(a.application_name::text, '') AS application_name, COALESCE(a.client_addr::text, '') AS client_addr, COALESCE(a.state::text, '') AS state, COALESCE(a.query::text, '') AS query, l.locktype, l.mode, l.granted, l.relation, l.virtualxid, l.transactionid FROM pg_locks l JOIN pg_stat_activity a ON a.pid = l.pid ), waiters AS ( SELECT * FROM locks WHERE NOT granted ), holders AS ( SELECT * FROM locks WHERE granted ) SELECT w.pid               AS waiting_pid, w.usename           AS waiting_user, w.datname           AS waiting_db, w.mode              AS waiting_mode, h.pid               AS blocking_pid, h.usename           AS blocking_user, h.mode              AS blocking_mode, h.query::text       AS blocking_query FROM waiters w JOIN holders h ON (w.locktype = h.locktype) AND ( (w.transactionid IS NOT NULL AND w.transactionid = h.transactionid) OR (w.relation      IS NOT NULL AND w.relation      = h.relation) OR (w.virtualxid    IS NOT NULL AND w.virtualxid    = h.virtualxid) ) ORDER BY w.pid",
        None,
    )
}
impl BlockingChainsStmt {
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
    ) -> BlockingChainsQuery<'c, 'a, 's, C, BlockingChains, 0> {
        BlockingChainsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<BlockingChainsBorrowed, tokio_postgres::Error> {
                Ok(BlockingChainsBorrowed {
                    waiting_pid: row.try_get(0)?,
                    waiting_user: row.try_get(1)?,
                    waiting_db: row.try_get(2)?,
                    waiting_mode: row.try_get(3)?,
                    blocking_pid: row.try_get(4)?,
                    blocking_user: row.try_get(5)?,
                    blocking_mode: row.try_get(6)?,
                    blocking_query: row.try_get(7)?,
                })
            },
            mapper: |it| BlockingChains::from(it),
        }
    }
}
