//! Hunter's phase 2 rules (#80) on broken fixtures: foreign keys without
//! an index, indexes that add nothing, autovacuum thresholds no table
//! reaches. Each fixture is broken, found, fixed and gone; and next to it
//! what looks similar but isn't, which must not be found.

use crate::common::*;
use crate::hunt::{found, hunt, no_errors, setup};
use neverlight_pgtop_core::hunt::{Finding, Kind, Severity};

fn evidence<'a>(f: &'a Finding, name: &str) -> &'a str {
    f.evidence
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.value.as_str())
        .unwrap_or_else(|| panic!("no {name} in {f:#?}"))
}

/// orders.customer_id references customers, with no index on it, at the
/// default thresholds: 50,000 rows put orders past 1 MiB. lines (a, b)
/// references heads (a, b) and an index leads with (b, a) in another
/// order: that one's covered. A partial index doesn't cover. shipments is
/// partitioned: its key is found once, not again for each partition's
/// copy (each past 1 MiB on its own), at the size of its partitions
/// together.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_foreign_key_without_an_index_is_found_until_indexed() {
    let customers = unique("hunt_customers");
    let orders = unique("hunt_orders");
    let heads = unique("hunt_heads");
    let lines = unique("hunt_lines");
    let shipments = unique("hunt_shipments");
    setup(&format!(
        "CREATE TABLE {customers} (id int PRIMARY KEY); \
         CREATE TABLE {orders} (id int, customer_id int REFERENCES {customers}); \
         CREATE INDEX ON {orders} (customer_id) WHERE id > 0; \
         INSERT INTO {customers} VALUES (1); \
         INSERT INTO {orders} SELECT g, 1 FROM generate_series(1, 50000) g; \
         UPDATE {customers} SET id = id; \
         CREATE TABLE {shipments} (id int, customer_id int REFERENCES {customers}) \
             PARTITION BY RANGE (id); \
         CREATE TABLE {shipments}_1 PARTITION OF {shipments} FOR VALUES FROM (0) TO (50001); \
         CREATE TABLE {shipments}_2 PARTITION OF {shipments} FOR VALUES FROM (50001) TO (100001); \
         INSERT INTO {shipments} SELECT g, 1 FROM generate_series(1, 100000) g; \
         CREATE TABLE {heads} (a int, b int, PRIMARY KEY (a, b)); \
         CREATE TABLE {lines} (a int, b int, n int, FOREIGN KEY (a, b) REFERENCES {heads}); \
         CREATE INDEX ON {lines} (b, a, n)"
    ))
    .await;
    let db = neverlight_pgtop();
    // The update reaches the statistics asynchronously.
    let broken = eventually("the update in the statistics", || async {
        let report = hunt(&db).await;
        let counted = found(&report, "schema.fk_unindexed", &orders).is_some_and(|f| {
            f.evidence
                .iter()
                .any(|e| e.name == "referenced_updates_and_deletes" && e.value != "0")
        });
        counted.then_some(report)
    })
    .await;
    setup(&format!("CREATE INDEX ON {orders} (customer_id)")).await;
    let fixed = hunt(&db).await;
    setup(&format!(
        "DROP TABLE {orders}, {shipments}, {customers}, {lines}, {heads}"
    ))
    .await;

    no_errors(&broken);
    let finding = found(&broken, "schema.fk_unindexed", &orders);
    assert_eq!(
        finding.map(|f| (f.severity, f.kind)),
        Some((Severity::Low, Kind::Advice)),
        "{broken:#?}"
    );
    let finding = finding.expect("found");
    assert_ne!(evidence(finding, "table_size"), "0 B", "{finding:#?}");
    assert!(
        found(&broken, "schema.fk_unindexed", &lines).is_none(),
        "(b, a, n) covers (a, b): {broken:#?}"
    );
    assert!(found(&fixed, "schema.fk_unindexed", &orders).is_none());
    let partitioned: Vec<_> = broken
        .findings
        .iter()
        .filter(|f| f.rule == "schema.fk_unindexed" && f.object.contains(&shipments))
        .collect();
    let [shipped] = partitioned[..] else {
        panic!("one finding for the partitioned table: {partitioned:#?}");
    };
    assert!(
        shipped.object.ends_with(&format!("on {shipments}")),
        "{shipped:#?}"
    );
    assert_ne!(evidence(shipped, "table_size"), "0 B", "{shipped:#?}");
}

/// Two copies of one index, and a plain index on a unique constraint's
/// column: the copy and the plain one are found. (a) under (a, b) is
/// redundant; under (d, a) a unique constraint's index, under (e, a) a
/// unique index of no constraint, and under (f, a) an exclusion
/// constraint's plain btree enforce something and aren't. A partitioned
/// table's duplicate is found once, at its partitions' size together, not
/// again for each partition's copy.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn duplicate_and_redundant_indexes_are_found_until_dropped() {
    let table = unique("hunt_overlap");
    let parted = unique("hunt_parted");
    let (first, copy, plain, short) = (
        format!("{table}_first"),
        format!("{table}_copy"),
        format!("{table}_plain"),
        format!("{table}_short"),
    );
    setup(&format!(
        "CREATE TABLE {table} (a int, b int, c int UNIQUE, d int UNIQUE, e int, f int, \
                                EXCLUDE USING btree (f WITH =)); \
         INSERT INTO {table} (b) SELECT generate_series(1, 1000); \
         CREATE INDEX {first} ON {table} (b); \
         CREATE INDEX {copy} ON {table} (b); \
         CREATE INDEX {plain} ON {table} (c); \
         CREATE INDEX {short} ON {table} (a); \
         CREATE INDEX ON {table} (a, b); \
         CREATE INDEX ON {table} (d, a); \
         CREATE UNIQUE INDEX ON {table} (e); \
         CREATE INDEX ON {table} (e, a); \
         CREATE INDEX ON {table} (f, a); \
         CREATE TABLE {parted} (id int) PARTITION BY RANGE (id); \
         CREATE TABLE {parted}_1 PARTITION OF {parted} FOR VALUES FROM (0) TO (1001); \
         CREATE TABLE {parted}_2 PARTITION OF {parted} FOR VALUES FROM (1001) TO (2001); \
         INSERT INTO {parted} SELECT generate_series(1, 2000); \
         CREATE INDEX {parted}_one ON {parted} (id); \
         CREATE INDEX {parted}_two ON {parted} (id)"
    ))
    .await;
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!("DROP INDEX {copy}, {plain}, {short}")).await;
    let fixed = hunt(&db).await;
    setup(&format!("DROP TABLE {table}, {parted}")).await;

    no_errors(&broken);
    let duplicate = |name: &str| found(&broken, "schema.index_duplicate", name);
    assert_eq!(
        duplicate(&copy).map(|f| (f.severity, f.kind)),
        Some((Severity::Low, Kind::Fact)),
        "{broken:#?}"
    );
    assert!(duplicate(&first).is_none(), "the older one is kept");
    let copied = duplicate(&copy).expect("found");
    assert_ne!(evidence(copied, "size"), "0 B", "{copied:#?}");
    let parted_found: Vec<_> = broken
        .findings
        .iter()
        .filter(|f| f.object.contains(&parted))
        .collect();
    let [parted_copy] = parted_found[..] else {
        panic!("one finding for the partitioned table: {parted_found:#?}");
    };
    assert!(
        parted_copy.object.contains(&format!("{parted}_two")),
        "{parted_copy:#?}"
    );
    assert_ne!(evidence(parted_copy, "size"), "0 B", "{parted_copy:#?}");
    assert!(
        duplicate(&plain).is_some(),
        "the unique constraint's is kept"
    );
    let redundant = found(&broken, "schema.index_redundant", &short);
    assert_eq!(redundant.map(|f| f.kind), Some(Kind::Advice), "{broken:#?}");
    let on_table: Vec<_> = broken
        .findings
        .iter()
        .filter(|f| f.object.contains(&table))
        .map(|f| f.object.as_str())
        .collect();
    assert_eq!(
        on_table.len(),
        3,
        "(d), (e) and (f) aren't redundant: {on_table:#?}"
    );
    assert!(fixed.findings.iter().all(|f| !f.object.contains(&table)));
}

/// A table that vacuums only once dead rows reach twice its size, and one
/// whose inserts never trigger a vacuum. A tuned threshold within the
/// table's size isn't found.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn autovacuum_thresholds_no_table_reaches_are_found_until_reset() {
    let lazy = unique("hunt_lazy");
    let appended = unique("hunt_appended");
    let tuned = unique("hunt_tuned");
    setup(&format!(
        "CREATE TABLE {lazy} (id int) WITH (autovacuum_vacuum_scale_factor = 2); \
         CREATE TABLE {appended} (id int) WITH (autovacuum_vacuum_insert_threshold = -1); \
         CREATE TABLE {tuned} (id int) WITH (autovacuum_vacuum_scale_factor = 0.05); \
         INSERT INTO {lazy} SELECT generate_series(1, 2000); \
         INSERT INTO {tuned} SELECT generate_series(1, 2000); \
         ANALYZE {lazy}, {tuned}"
    ))
    .await;
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!(
        "ALTER TABLE {lazy} RESET (autovacuum_vacuum_scale_factor); \
         ALTER TABLE {appended} RESET (autovacuum_vacuum_insert_threshold)"
    ))
    .await;
    let fixed = hunt(&db).await;
    setup(&format!("DROP TABLE {lazy}, {appended}, {tuned}")).await;

    no_errors(&broken);
    let rule = "vacuum.autovacuum_unreachable";
    let finding = found(&broken, rule, &lazy);
    assert_eq!(
        finding.map(|f| (f.severity, f.title)),
        Some((Severity::Low, "Autovacuum threshold above the table's size")),
        "{broken:#?}"
    );
    let finding = found(&broken, rule, &appended);
    assert_eq!(
        finding.map(|f| f.title),
        Some("Insert-driven autovacuum off for a table"),
        "{broken:#?}"
    );
    assert!(found(&broken, rule, &tuned).is_none());
    assert!(found(&fixed, rule, &lazy).is_none());
    assert!(found(&fixed, rule, &appended).is_none());
}
