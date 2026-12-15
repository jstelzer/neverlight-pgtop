//! Hunter's phase 3 rules (#80) on broken fixtures: SECURITY DEFINER
//! without a search_path, schemas anyone can create in, privileged logins,
//! grants to PUBLIC. Each found, fixed and gone; next to each what looks
//! similar and must not be found.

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

/// A SECURITY DEFINER function with no search_path is found; one with
/// its own, and a plain function, aren't.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_definer_function_without_a_search_path_is_found_until_it_has_one() {
    let bare = unique("hunt_definer");
    let pinned = unique("hunt_pinned");
    let invoker = unique("hunt_invoker");
    setup(&format!(
        "CREATE FUNCTION {bare}() RETURNS int LANGUAGE sql SECURITY DEFINER AS 'SELECT 1'; \
         CREATE FUNCTION {pinned}() RETURNS int LANGUAGE sql SECURITY DEFINER \
             SET search_path = pg_catalog, pg_temp AS 'SELECT 1'; \
         CREATE FUNCTION {invoker}() RETURNS int LANGUAGE sql AS 'SELECT 1'"
    ))
    .await;
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!(
        "ALTER FUNCTION {bare}() SET search_path = pg_catalog, pg_temp"
    ))
    .await;
    let fixed = hunt(&db).await;
    setup(&format!("DROP FUNCTION {bare}(), {pinned}(), {invoker}()")).await;

    no_errors(&broken);
    let rule = "security.definer_search_path";
    let finding = found(&broken, rule, &bare).expect("found");
    assert_eq!(
        (finding.severity, finding.kind),
        (Severity::High, Kind::Fact)
    );
    assert_eq!(finding.object, format!("function public.{bare}()"));
    assert_eq!(evidence(finding, "owner_is_superuser"), "true");
    assert_eq!(evidence(finding, "executable_by_public"), "true");
    assert!(found(&broken, rule, &pinned).is_none());
    assert!(found(&broken, rule, &invoker).is_none());
    assert!(found(&fixed, rule, &bare).is_none());
}

/// CREATE granted to PUBLIC on a schema is found until revoked. The
/// public schema of a database made on 15 or later isn't.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn a_schema_anyone_can_create_in_is_found_until_revoked() {
    let schema = unique("hunt_open");
    setup(&format!(
        "CREATE SCHEMA {schema}; GRANT CREATE ON SCHEMA {schema} TO PUBLIC"
    ))
    .await;
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!("REVOKE CREATE ON SCHEMA {schema} FROM PUBLIC")).await;
    let fixed = hunt(&db).await;
    setup(&format!("DROP SCHEMA {schema}")).await;

    no_errors(&broken);
    let rule = "security.public_create";
    let finding = found(&broken, rule, &schema);
    assert_eq!(
        finding.map(|f| f.severity),
        Some(Severity::High),
        "{broken:#?}"
    );
    assert!(
        !broken
            .findings
            .iter()
            .any(|f| f.rule == rule && f.object == "schema public"),
        "{broken:#?}"
    );
    assert!(found(&fixed, rule, &schema).is_none());
}

/// Login roles with SUPERUSER or BYPASSRLS are found until stripped of
/// it; a superuser that can't log in isn't, nor the bootstrap superuser
/// the tests connect as.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn privileged_logins_are_found_until_stripped() {
    let admin = unique("hunt_admin");
    let reporting = unique("hunt_reporting");
    let group = unique("hunt_group");
    setup(&format!(
        "CREATE ROLE {admin} LOGIN SUPERUSER; \
         CREATE ROLE {reporting} LOGIN BYPASSRLS; \
         CREATE ROLE {group} NOLOGIN SUPERUSER"
    ))
    .await;
    let db = neverlight_pgtop();
    let broken = hunt(&db).await;
    setup(&format!(
        "ALTER ROLE {admin} NOSUPERUSER; ALTER ROLE {reporting} NOBYPASSRLS"
    ))
    .await;
    let fixed = hunt(&db).await;
    setup(&format!("DROP ROLE {admin}, {reporting}, {group}")).await;

    no_errors(&broken);
    let rule = "security.privileged_login";
    let titles = |name: &str| found(&broken, rule, name).map(|f| (f.severity, f.title));
    assert_eq!(
        titles(&admin),
        Some((Severity::High, "Superuser that can log in")),
        "{broken:#?}"
    );
    assert_eq!(
        titles(&reporting),
        Some((
            Severity::High,
            "Role bypassing row-level security that can log in"
        ))
    );
    assert!(titles(&group).is_none(), "NOLOGIN");
    assert!(
        !broken
            .findings
            .iter()
            .any(|f| f.rule == rule && f.object == "role postgres"),
        "the bootstrap superuser: {broken:#?}"
    );
    assert!(found(&fixed, rule, &admin).is_none());
    assert!(found(&fixed, rule, &reporting).is_none());
}

/// Grants to PUBLIC, one finding a schema, through their lifecycle: a
/// schema of tables with mixed grants, and grants to a named role that
/// must not count, is high; with the writes revoked, the same finding is
/// medium; with the rest revoked, gone. Each privilege is counted, every
/// object named, and whether PUBLIC can use the schema reported: the
/// named role's USAGE (an ACL with the owner's in it) isn't PUBLIC's.
/// pg_stat_statements' own grant (an extension's) isn't found.
#[tokio::test]
#[ignore = "needs a database: just test-live <pg>"]
async fn grants_to_public_rise_and_fall_with_what_they_allow() {
    let schema = unique("hunt_granted");
    let open = unique("hunt_reachable");
    let named = unique("hunt_named");
    setup(&format!(
        "CREATE ROLE {named}; \
         CREATE SCHEMA {schema}; GRANT USAGE ON SCHEMA {schema} TO {named}; \
         CREATE TABLE {schema}.ledger (id int); \
         CREATE TABLE {schema}.notes (id int); \
         CREATE TABLE {schema}.prices (id int); \
         CREATE TABLE {schema}.private (id int); \
         GRANT SELECT ON {schema}.ledger, {schema}.notes, {schema}.prices TO PUBLIC; \
         GRANT INSERT, UPDATE ON {schema}.notes TO PUBLIC; \
         GRANT DELETE ON {schema}.ledger TO PUBLIC; \
         GRANT ALL ON {schema}.private TO {named}; \
         CREATE SCHEMA {open}; GRANT USAGE ON SCHEMA {open} TO PUBLIC; \
         CREATE TABLE {open}.shared (id int); GRANT SELECT ON {open}.shared TO PUBLIC"
    ))
    .await;
    let db = neverlight_pgtop();
    let mixed = hunt(&db).await;
    setup(&format!(
        "REVOKE INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA {schema} FROM PUBLIC"
    ))
    .await;
    let reads = hunt(&db).await;
    setup(&format!(
        "REVOKE ALL ON ALL TABLES IN SCHEMA {schema}, {open} FROM PUBLIC"
    ))
    .await;
    let none = hunt(&db).await;
    setup(&format!(
        "DROP SCHEMA {schema}, {open} CASCADE; DROP ROLE {named}"
    ))
    .await;

    no_errors(&mixed);
    let rule = "security.public_grants";
    let in_schema =
        |report: &neverlight_pgtop_core::hunt::Report, schema: &str| -> Vec<[String; 5]> {
            report
                .findings
                .iter()
                .filter(|f| f.rule == rule && f.object == format!("schema {schema}"))
                .map(|f| {
                    [
                        f.severity.label().to_string(),
                        evidence(f, "by_privilege").to_string(),
                        evidence(f, "objects").to_string(),
                        evidence(f, "object_names").to_string(),
                        evidence(f, "public_can_use_schema").to_string(),
                    ]
                })
                .collect()
        };
    let row = |cells: [&str; 5]| cells.map(str::to_string);
    assert_eq!(
        in_schema(&mixed, &schema),
        [row([
            "HIGH",
            "DELETE=1, INSERT=1, SELECT=3, UPDATE=1",
            "3",
            "ledger, notes, prices",
            "false",
        ])],
        "{mixed:#?}"
    );
    assert_eq!(
        in_schema(&reads, &schema),
        [row([
            "MEDIUM",
            "SELECT=3",
            "3",
            "ledger, notes, prices",
            "false"
        ])],
        "{reads:#?}"
    );
    assert_eq!(in_schema(&none, &schema), Vec::<[String; 5]>::new());
    assert_eq!(
        in_schema(&mixed, &open),
        [row(["MEDIUM", "SELECT=1", "1", "shared", "true"])],
        "{mixed:#?}"
    );
    assert!(found(&none, rule, &open).is_none());
    assert!(
        !mixed
            .findings
            .iter()
            .any(|f| f.rule == rule && evidence(f, "object_names").contains("pg_stat_statements")),
        "an extension's grant: {mixed:#?}"
    );
}
