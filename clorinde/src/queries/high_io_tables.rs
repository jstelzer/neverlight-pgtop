// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
#[derive(Debug, Clone, PartialEq)]
pub struct HighIoTables {
    pub table: String,
    pub seq_scan: i64,
    pub idx_scan: i64,
    pub n_tup_ins: i64,
    pub n_tup_upd: i64,
    pub n_tup_del: i64,
}
pub struct HighIoTablesBorrowed<'a> {
    pub table: &'a str,
    pub seq_scan: i64,
    pub idx_scan: i64,
    pub n_tup_ins: i64,
    pub n_tup_upd: i64,
    pub n_tup_del: i64,
}
impl<'a> From<HighIoTablesBorrowed<'a>> for HighIoTables {
    fn from(
        HighIoTablesBorrowed {
            table,
            seq_scan,
            idx_scan,
            n_tup_ins,
            n_tup_upd,
            n_tup_del,
        }: HighIoTablesBorrowed<'a>,
    ) -> Self {
        Self {
            table: table.into(),
            seq_scan,
            idx_scan,
            n_tup_ins,
            n_tup_upd,
            n_tup_del,
        }
    }
}
impl HighIoTables {
    pub fn field_metadata() -> &'static [FieldMeta] {
        static META: &[FieldMeta] = &[
            FieldMeta {
                name: "table",
                data_type: "String",
            },
            FieldMeta {
                name: "seq_scan",
                data_type: "i64",
            },
            FieldMeta {
                name: "idx_scan",
                data_type: "i64",
            },
            FieldMeta {
                name: "n_tup_ins",
                data_type: "i64",
            },
            FieldMeta {
                name: "n_tup_upd",
                data_type: "i64",
            },
            FieldMeta {
                name: "n_tup_del",
                data_type: "i64",
            },
        ];
        META
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct HighIoTablesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
    extractor: fn(&tokio_postgres::Row) -> Result<HighIoTablesBorrowed, tokio_postgres::Error>,
    mapper: fn(HighIoTablesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HighIoTablesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HighIoTablesBorrowed) -> R,
    ) -> HighIoTablesQuery<'c, 'a, 's, C, R, N> {
        HighIoTablesQuery {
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
pub fn high_io_tables() -> HighIoTablesStmt {
    HighIoTablesStmt(crate::client::async_::Stmt::new(
        "SELECT relname::text AS table, seq_scan, idx_scan, n_tup_ins, n_tup_upd, n_tup_del FROM pg_stat_user_tables ORDER BY seq_scan DESC LIMIT 10",
    ))
}
pub struct HighIoTablesStmt(crate::client::async_::Stmt);
impl HighIoTablesStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> HighIoTablesQuery<'c, 'a, 's, C, HighIoTables, 0> {
        HighIoTablesQuery {
            client,
            params: [],
            stmt: &mut self.0,
            extractor:
                |row: &tokio_postgres::Row| -> Result<HighIoTablesBorrowed, tokio_postgres::Error> {
                    Ok(HighIoTablesBorrowed {
                        table: row.try_get(0)?,
                        seq_scan: row.try_get(1)?,
                        idx_scan: row.try_get(2)?,
                        n_tup_ins: row.try_get(3)?,
                        n_tup_upd: row.try_get(4)?,
                        n_tup_del: row.try_get(5)?,
                    })
                },
            mapper: |it| HighIoTables::from(it),
        }
    }
}
