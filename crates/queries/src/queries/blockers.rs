// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct BlockingChains {
    pub waiting_pid: i32,
    pub waiting_user: String,
    pub waiting_db: String,
    pub waiting_mode: String,
    pub waiting_for: String,
    pub blocking_pid: i32,
    pub blocking_user: String,
    pub blocking_state: String,
    pub waiting_query: String,
    pub blocking_query: String,
}
pub struct BlockingChainsBorrowed<'a> {
    pub waiting_pid: i32,
    pub waiting_user: &'a str,
    pub waiting_db: &'a str,
    pub waiting_mode: &'a str,
    pub waiting_for: &'a str,
    pub blocking_pid: i32,
    pub blocking_user: &'a str,
    pub blocking_state: &'a str,
    pub waiting_query: &'a str,
    pub blocking_query: &'a str,
}
impl<'a> From<BlockingChainsBorrowed<'a>> for BlockingChains {
    fn from(
        BlockingChainsBorrowed {
            waiting_pid,
            waiting_user,
            waiting_db,
            waiting_mode,
            waiting_for,
            blocking_pid,
            blocking_user,
            blocking_state,
            waiting_query,
            blocking_query,
        }: BlockingChainsBorrowed<'a>,
    ) -> Self {
        Self {
            waiting_pid,
            waiting_user: waiting_user.into(),
            waiting_db: waiting_db.into(),
            waiting_mode: waiting_mode.into(),
            waiting_for: waiting_for.into(),
            blocking_pid,
            blocking_user: blocking_user.into(),
            blocking_state: blocking_state.into(),
            waiting_query: waiting_query.into(),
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
                name: "waiting_for",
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
                name: "blocking_state",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "waiting_query",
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
        "SELECT w.pid AS waiting_pid, COALESCE(w.usename::text, '') AS waiting_user, COALESCE(w.datname::text, '') AS waiting_db, COALESCE(wl.mode, '') AS waiting_mode, COALESCE((now() - w.query_start)::text, '') AS waiting_for, b.pid AS blocking_pid, COALESCE(b.usename::text, '') AS blocking_user, COALESCE(b.state, '') AS blocking_state, COALESCE(w.query::text, '') AS waiting_query, COALESCE(b.query::text, '') AS blocking_query FROM pg_stat_activity w CROSS JOIN LATERAL unnest(pg_blocking_pids(w.pid)) AS blocker(pid) JOIN pg_stat_activity b ON b.pid = blocker.pid LEFT JOIN LATERAL ( SELECT l.mode FROM pg_locks l WHERE l.pid = w.pid AND NOT l.granted LIMIT 1 ) wl ON true WHERE w.wait_event_type = 'Lock' ORDER BY w.pid, b.pid",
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
                    waiting_for: row.try_get(4)?,
                    blocking_pid: row.try_get(5)?,
                    blocking_user: row.try_get(6)?,
                    blocking_state: row.try_get(7)?,
                    waiting_query: row.try_get(8)?,
                    blocking_query: row.try_get(9)?,
                })
            },
            mapper: |it| BlockingChains::from(it),
        }
    }
}
