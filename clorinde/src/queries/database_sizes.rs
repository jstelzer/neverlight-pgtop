// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
#[derive(Debug, Clone, PartialEq)]
pub struct DatabaseSizes {
    pub datname: String,
    pub size: String,
}
pub struct DatabaseSizesBorrowed<'a> {
    pub datname: &'a str,
    pub size: &'a str,
}
impl<'a> From<DatabaseSizesBorrowed<'a>> for DatabaseSizes {
    fn from(DatabaseSizesBorrowed { datname, size }: DatabaseSizesBorrowed<'a>) -> Self {
        Self {
            datname: datname.into(),
            size: size.into(),
        }
    }
}
impl DatabaseSizes {
    pub fn field_metadata() -> &'static [FieldMeta] {
        static META: &[FieldMeta] = &[
            FieldMeta {
                name: "datname",
                data_type: "String",
            },
            FieldMeta {
                name: "size",
                data_type: "String",
            },
        ];
        META
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct DatabaseSizesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
    extractor: fn(&tokio_postgres::Row) -> Result<DatabaseSizesBorrowed, tokio_postgres::Error>,
    mapper: fn(DatabaseSizesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> DatabaseSizesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(DatabaseSizesBorrowed) -> R,
    ) -> DatabaseSizesQuery<'c, 'a, 's, C, R, N> {
        DatabaseSizesQuery {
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
pub fn database_sizes() -> DatabaseSizesStmt {
    DatabaseSizesStmt(crate::client::async_::Stmt::new(
        "SELECT datname::text, pg_size_pretty(pg_database_size(datname)) AS size FROM pg_database ORDER BY pg_database_size(datname) DESC",
    ))
}
pub struct DatabaseSizesStmt(crate::client::async_::Stmt);
impl DatabaseSizesStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> DatabaseSizesQuery<'c, 'a, 's, C, DatabaseSizes, 0> {
        DatabaseSizesQuery {
            client,
            params: [],
            stmt: &mut self.0,
            extractor:
                |row: &tokio_postgres::Row| -> Result<DatabaseSizesBorrowed, tokio_postgres::Error> {
                    Ok(DatabaseSizesBorrowed {
                        datname: row.try_get(0)?,
                        size: row.try_get(1)?,
                    })
                },
            mapper: |it| DatabaseSizes::from(it),
        }
    }
}
