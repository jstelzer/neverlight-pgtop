//! The size panes from before the health queries (#32), each against an
//! object made to show in it: a table with an index and TOASTed rows in a
//! schema of its own, and a database.

use crate::common::*;

/// A schema holding one table of `rows` rows (an index on id, a TOASTed
/// text column); returns the schema and the table.
async fn sized(setup: &tokio_postgres::Client, rows: i32) -> (String, String) {
    let schema = unique("pgtop_sized");
    let table = "big".to_string();
    setup
        .batch_execute(&format!(
            "CREATE SCHEMA {schema}; \
             CREATE TABLE {schema}.{table} (id int PRIMARY KEY, body text); \
             ALTER TABLE {schema}.{table} ALTER body SET STORAGE EXTERNAL; \
             INSERT INTO {schema}.{table} \
                 SELECT i, repeat(md5(i::text), 100) FROM generate_series(1, {rows}) i; \
             ANALYZE {schema}.{table}; SELECT pg_stat_force_next_flush();"
        ))
        .await
        .expect("a sized table");
    (schema, table)
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn size_panes_show_a_table_its_index_toast_and_schema() {
    let setup = setup_session().await;
    let (schema, table) = sized(&setup, 2000).await;
    let db = pgtop();

    let tables = db.largest_tables().await.expect("largest_tables");
    let Some(t) = tables
        .iter()
        .find(|r| r.schema == schema && r.table == table)
    else {
        panic!("{schema}.{table} not in largest_tables: {tables:#?}");
    };
    assert!(
        t.table_bytes > 0 && t.index_bytes > 0 && t.toast_bytes > 0,
        "{t:?}"
    );
    // The total also counts the free space and visibility maps.
    assert!(
        t.total_bytes >= t.table_bytes + t.index_bytes + t.toast_bytes,
        "{t:?}"
    );

    let indexes = db.largest_indexes().await.expect("largest_indexes");
    let index = format!("{table}_pkey");
    let Some(i) = indexes
        .iter()
        .find(|r| r.schema == schema && r.index_name == index)
    else {
        panic!("{schema}.{index} not in largest_indexes: {indexes:#?}");
    };
    assert_eq!(
        (i.on_relation.as_str(), i.index_bytes),
        (table.as_str(), t.index_bytes)
    );

    let schemas = db.schema_by_size().await.expect("schema_by_size");
    let Some(s) = schemas.iter().find(|r| r.schema_name == schema) else {
        panic!("{schema} not in schema_by_size: {schemas:#?}");
    };
    assert!(s.total_size_bytes >= t.total_bytes, "{s:?} vs {t:?}");

    let toast = eventually("the TOASTed rows' statistics", || async {
        let rows = db.toast_stats().await.expect("toast_stats");
        rows.into_iter()
            .find(|r| r.schema_name == schema && r.table_name == table && r.toast_live_tuples > 0)
    })
    .await;
    assert!(toast.toast_table_bytes > 0, "{toast:?}");
    // largest_tables' toast_bytes is the TOAST table's total, its maps
    // included; toast_stats counts its heap and index.
    assert!(
        toast.toast_total_bytes <= t.toast_bytes,
        "{toast:?} vs {t:?}"
    );

    setup
        .batch_execute(&format!("DROP SCHEMA {schema} CASCADE"))
        .await
        .expect("drop");
}

#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn database_sizes_lists_every_database() {
    let setup = setup_session().await;
    let database = unique("pgtop_sized_db");
    setup
        .batch_execute(&format!("CREATE DATABASE {database}"))
        .await
        .expect("create database");
    let rows = pgtop().database_sizes().await.expect("database_sizes");
    for name in ["postgres", database.as_str()] {
        let Some(row) = rows.iter().find(|r| r.datname == name) else {
            panic!("{name} not listed: {rows:#?}");
        };
        assert!(row.size_bytes > 0, "{row:?}");
    }
    setup
        .batch_execute(&format!("DROP DATABASE {database}"))
        .await
        .expect("drop database");
}
