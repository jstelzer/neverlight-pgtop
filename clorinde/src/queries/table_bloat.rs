// This file was generated with `clorinde`. Do not modify.

use crate::types::FieldMeta;
#[derive(Debug, Clone, PartialEq)]
pub struct TableBloat {
    pub current_database: String,
    pub schemaname: String,
    pub tablename: String,
    pub tbloat: String,
    pub wastedbytes: String,
    pub iname: String,
    pub ibloat: String,
    pub wastedibytes: f64,
}
pub struct TableBloatBorrowed<'a> {
    pub current_database: &'a str,
    pub schemaname: &'a str,
    pub tablename: &'a str,
    pub tbloat: &'a str,
    pub wastedbytes: &'a str,
    pub iname: &'a str,
    pub ibloat: &'a str,
    pub wastedibytes: f64,
}
impl<'a> From<TableBloatBorrowed<'a>> for TableBloat {
    fn from(
        TableBloatBorrowed {
            current_database,
            schemaname,
            tablename,
            tbloat,
            wastedbytes,
            iname,
            ibloat,
            wastedibytes,
        }: TableBloatBorrowed<'a>,
    ) -> Self {
        Self {
            current_database: current_database.into(),
            schemaname: schemaname.into(),
            tablename: tablename.into(),
            tbloat: tbloat.into(),
            wastedbytes: wastedbytes.into(),
            iname: iname.into(),
            ibloat: ibloat.into(),
            wastedibytes,
        }
    }
}
impl TableBloat {
    pub fn field_metadata() -> &'static [FieldMeta] {
        static META: &[FieldMeta] = &[
            FieldMeta {
                name: "current_database",
                data_type: "String",
            },
            FieldMeta {
                name: "schemaname",
                data_type: "String",
            },
            FieldMeta {
                name: "tablename",
                data_type: "String",
            },
            FieldMeta {
                name: "tbloat",
                data_type: "String",
            },
            FieldMeta {
                name: "wastedbytes",
                data_type: "String",
            },
            FieldMeta {
                name: "iname",
                data_type: "String",
            },
            FieldMeta {
                name: "ibloat",
                data_type: "String",
            },
            FieldMeta {
                name: "wastedibytes",
                data_type: "f64",
            },
        ];
        META
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct TableBloatQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    stmt: &'s mut crate::client::async_::Stmt,
    extractor: fn(&tokio_postgres::Row) -> Result<TableBloatBorrowed, tokio_postgres::Error>,
    mapper: fn(TableBloatBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> TableBloatQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(TableBloatBorrowed) -> R,
    ) -> TableBloatQuery<'c, 'a, 's, C, R, N> {
        TableBloatQuery {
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
pub fn table_bloat() -> TableBloatStmt {
    TableBloatStmt(crate::client::async_::Stmt::new(
        "WITH foo AS ( SELECT schemaname, tablename, hdr, ma, bs, SUM((1-null_frac)*avg_width) AS datawidth, MAX(null_frac) AS maxfracsum, hdr + ( SELECT 1 + COUNT(*)/8 FROM pg_stats s2 WHERE null_frac <> 0 AND s2.schemaname = s.schemaname AND s2.tablename = s.tablename ) AS nullhdr FROM pg_stats s, ( SELECT (SELECT current_setting('block_size')::NUMERIC) AS bs, CASE WHEN SUBSTRING(v,12,3) IN ('8.0','8.1','8.2') THEN 27 ELSE 23 END AS hdr, CASE WHEN v ~ 'mingw32' THEN 8 ELSE 4 END AS ma FROM (SELECT version() AS v) AS foo ) AS constants GROUP BY 1,2,3,4,5 ), rs AS ( SELECT ma, bs, schemaname, tablename, (datawidth + (hdr + ma - (CASE WHEN hdr%ma=0 THEN ma ELSE hdr%ma END)))::NUMERIC AS datahdr, (maxfracsum * (nullhdr + ma - (CASE WHEN nullhdr%ma=0 THEN ma ELSE nullhdr%ma END))) AS nullhdr2 FROM foo ), sml AS ( SELECT schemaname, tablename, cc.reltuples, cc.relpages, bs, CEIL((cc.reltuples * ((datahdr + ma - (CASE WHEN datahdr%ma=0 THEN ma ELSE datahdr%ma END)) + nullhdr2 + 4)) / (bs-20::FLOAT)) AS otta, COALESCE(c2.relname,'?') AS iname, COALESCE(c2.reltuples,0) AS ituples, COALESCE(c2.relpages,0) AS ipages, COALESCE(CEIL((c2.reltuples * (datahdr-12)) / (bs-20::FLOAT)),0) AS iotta FROM rs JOIN pg_class cc ON cc.relname = rs.tablename JOIN pg_namespace nn ON cc.relnamespace = nn.oid AND nn.nspname = rs.schemaname AND nn.nspname <> 'information_schema' LEFT JOIN pg_index i ON indrelid = cc.oid LEFT JOIN pg_class c2 ON c2.oid = i.indexrelid ) SELECT current_database()::text as current_database, sml.schemaname::text, sml.tablename::text, ROUND((CASE WHEN sml.otta=0 THEN 0.0 ELSE sml.relpages::FLOAT/sml.otta END)::NUMERIC,1)::text AS tbloat, (CASE WHEN sml.relpages < sml.otta THEN 0 ELSE sml.bs*(sml.relpages-sml.otta)::BIGINT END)::text AS wastedbytes, sml.iname::text, ROUND((CASE WHEN sml.iotta=0 OR sml.ipages=0 THEN 0.0 ELSE sml.ipages::FLOAT/sml.iotta END)::NUMERIC,1)::text AS ibloat, (CASE WHEN sml.ipages < sml.iotta THEN 0 ELSE sml.bs*(sml.ipages-sml.iotta) END) AS wastedibytes FROM sml ORDER BY wastedbytes DESC",
    ))
}
pub struct TableBloatStmt(crate::client::async_::Stmt);
impl TableBloatStmt {
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s mut self,
        client: &'c C,
    ) -> TableBloatQuery<'c, 'a, 's, C, TableBloat, 0> {
        TableBloatQuery {
            client,
            params: [],
            stmt: &mut self.0,
            extractor:
                |row: &tokio_postgres::Row| -> Result<TableBloatBorrowed, tokio_postgres::Error> {
                    Ok(TableBloatBorrowed {
                        current_database: row.try_get(0)?,
                        schemaname: row.try_get(1)?,
                        tablename: row.try_get(2)?,
                        tbloat: row.try_get(3)?,
                        wastedbytes: row.try_get(4)?,
                        iname: row.try_get(5)?,
                        ibloat: row.try_get(6)?,
                        wastedibytes: row.try_get(7)?,
                    })
                },
            mapper: |it| TableBloat::from(it),
        }
    }
}
