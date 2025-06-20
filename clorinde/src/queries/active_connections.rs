// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveConnections {
    pub datname: String,
    pub usename: String,
    pub client_addr: std::net::IpAddr,
    pub application_name: String,
    pub state: String,
    pub query_start: chrono::DateTime<chrono::FixedOffset>,
    pub query: String,
}
pub struct ActiveConnectionsBorrowed<'a> {
    pub datname: &'a str,
    pub usename: &'a str,
    pub client_addr: std::net::IpAddr,
    pub application_name: &'a str,
    pub state: &'a str,
    pub query_start: chrono::DateTime<chrono::FixedOffset>,
    pub query: &'a str,
}
impl<'a> From<ActiveConnectionsBorrowed<'a>> for ActiveConnections {
    fn from(
        ActiveConnectionsBorrowed {
            datname,
            usename,
            client_addr,
            application_name,
            state,
            query_start,
            query,
        }: ActiveConnectionsBorrowed<'a>,
    ) -> Self {
        Self {
            datname: datname.into(),
            usename: usename.into(),
            client_addr,
            application_name: application_name.into(),
            state: state.into(),
            query_start,
            query: query.into(),
        }
    }
}
impl ActiveConnections {
    pub fn field_metadata() -> &'static [FieldMeta] {
        static META: &[FieldMeta] = &[
            FieldMeta {
                name: "datname",
                data_type: "String",
            },
            FieldMeta {
                name: "usename",
                data_type: "String",
            },
            FieldMeta {
                name: "client_addr",
                data_type: "std::net::IpAddr",
            },
            FieldMeta {
                name: "application_name",
                data_type: "String",
            },
            FieldMeta {
                name: "state",
                data_type: "String",
            },
            FieldMeta {
                name: "query_start",
                data_type: "chrono::DateTime<chrono::FixedOffset>",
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
pub struct ActiveConnectionsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
    extractor: fn(&tokio_postgres::Row) -> Result<ActiveConnectionsBorrowed, tokio_postgres::Error>,
    mapper: fn(ActiveConnectionsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ActiveConnectionsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ActiveConnectionsBorrowed) -> R,
    ) -> ActiveConnectionsQuery<'c, 'a, 's, C, R, N> {
        ActiveConnectionsQuery {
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
pub fn active_connections() -> ActiveConnectionsStmt {
    ActiveConnectionsStmt(crate::client::async_::Stmt::new(
        "SELECT datname::text, usename::text, client_addr, application_name, state, query_start, query FROM pg_stat_activity ORDER BY query_start DESC",
    ))
}
pub struct ActiveConnectionsStmt(crate::client::async_::Stmt);
impl ActiveConnectionsStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> ActiveConnectionsQuery<'c, 'a, 's, C, ActiveConnections, 0> {
        ActiveConnectionsQuery {
            client,
            params: [],
            stmt: &mut self.0,
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ActiveConnectionsBorrowed, tokio_postgres::Error> {
                Ok(ActiveConnectionsBorrowed {
                    datname: row.try_get(0)?,
                    usename: row.try_get(1)?,
                    client_addr: row.try_get(2)?,
                    application_name: row.try_get(3)?,
                    state: row.try_get(4)?,
                    query_start: row.try_get(5)?,
                    query: row.try_get(6)?,
                })
            },
            mapper: |it| ActiveConnections::from(it),
        }
    }
}
