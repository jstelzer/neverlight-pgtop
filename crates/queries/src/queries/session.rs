// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct SessionGuards {
    pub application_name: String,
    pub read_only: String,
    pub transaction_read_only: String,
    pub statement_timeout: String,
    pub lock_timeout: String,
    pub idle_in_transaction_timeout: String,
    pub ssl: bool,
    pub tls_version: String,
}
pub struct SessionGuardsBorrowed<'a> {
    pub application_name: &'a str,
    pub read_only: &'a str,
    pub transaction_read_only: &'a str,
    pub statement_timeout: &'a str,
    pub lock_timeout: &'a str,
    pub idle_in_transaction_timeout: &'a str,
    pub ssl: bool,
    pub tls_version: &'a str,
}
impl<'a> From<SessionGuardsBorrowed<'a>> for SessionGuards {
    fn from(
        SessionGuardsBorrowed {
            application_name,
            read_only,
            transaction_read_only,
            statement_timeout,
            lock_timeout,
            idle_in_transaction_timeout,
            ssl,
            tls_version,
        }: SessionGuardsBorrowed<'a>,
    ) -> Self {
        Self {
            application_name: application_name.into(),
            read_only: read_only.into(),
            transaction_read_only: transaction_read_only.into(),
            statement_timeout: statement_timeout.into(),
            lock_timeout: lock_timeout.into(),
            idle_in_transaction_timeout: idle_in_transaction_timeout.into(),
            ssl,
            tls_version: tls_version.into(),
        }
    }
}
impl SessionGuards {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "application_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "read_only",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "transaction_read_only",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "statement_timeout",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "lock_timeout",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "idle_in_transaction_timeout",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "ssl",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "tls_version",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct SessionGuardsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<SessionGuardsBorrowed, tokio_postgres::Error>,
    mapper: fn(SessionGuardsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> SessionGuardsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(SessionGuardsBorrowed) -> R,
    ) -> SessionGuardsQuery<'c, 'a, 's, C, R, N> {
        SessionGuardsQuery {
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
pub struct SessionGuardsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn session_guards() -> SessionGuardsStmt {
    SessionGuardsStmt(
        "SELECT current_setting('application_name') AS application_name, current_setting('default_transaction_read_only') AS read_only, current_setting('transaction_read_only') AS transaction_read_only, current_setting('statement_timeout') AS statement_timeout, current_setting('lock_timeout') AS lock_timeout, current_setting('idle_in_transaction_session_timeout') AS idle_in_transaction_timeout, COALESCE(s.ssl, false) AS ssl, COALESCE(s.version, 'none') AS tls_version FROM pg_stat_ssl s WHERE s.pid = pg_backend_pid()",
        None,
    )
}
impl SessionGuardsStmt {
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
    ) -> SessionGuardsQuery<'c, 'a, 's, C, SessionGuards, 0> {
        SessionGuardsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<SessionGuardsBorrowed, tokio_postgres::Error> {
                    Ok(SessionGuardsBorrowed {
                        application_name: row.try_get(0)?,
                        read_only: row.try_get(1)?,
                        transaction_read_only: row.try_get(2)?,
                        statement_timeout: row.try_get(3)?,
                        lock_timeout: row.try_get(4)?,
                        idle_in_transaction_timeout: row.try_get(5)?,
                        ssl: row.try_get(6)?,
                        tls_version: row.try_get(7)?,
                    })
                },
            mapper: |it| SessionGuards::from(it),
        }
    }
}
