//! Phase 3's rules (#80) against canned rows: every one a fact, and high
//! but for reads granted to PUBLIC.

use super::*;
use crate::hunt::{Finding, Kind, Severity};
use neverlight_pgtop_queries::queries::hunt::{
    HuntDefinerFunctions, HuntPrivilegedLogins, HuntPublicCreate, HuntPublicGrants,
};

fn judged(found: &[Finding]) -> Vec<(&'static str, Severity, Kind)> {
    found.iter().map(|f| (f.rule, f.severity, f.kind)).collect()
}

fn evidence<'a>(f: &'a Finding, name: &str) -> &'a str {
    f.evidence
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.value.as_str())
        .unwrap_or_else(|| panic!("no {name} in {f:#?}"))
}

#[test]
fn a_definer_function_without_a_search_path_is_high() {
    let found = definer_search_path(&[HuntDefinerFunctions {
        function_name: "public.grant_me(text)".into(),
        owner: "app_owner".into(),
        owner_superuser: true,
        public_execute: true,
        extension: String::new(),
    }]);
    assert_eq!(
        judged(&found),
        [("security.definer_search_path", Severity::High, Kind::Fact)]
    );
    assert_eq!(found[0].object, "function public.grant_me(text)");
    assert_eq!(evidence(&found[0], "owner_is_superuser"), "true");
    assert_eq!(evidence(&found[0], "executable_by_public"), "true");
}

#[test]
fn a_schema_anyone_can_create_in_is_high() {
    let found = public_create(&[HuntPublicCreate {
        schema_name: "public".into(),
        owner: "pg_database_owner".into(),
    }]);
    assert_eq!(
        judged(&found),
        [("security.public_create", Severity::High, Kind::Fact)]
    );
    assert_eq!(found[0].object, "schema public");
}

#[test]
fn superuser_and_bypassrls_logins_are_high_and_say_which() {
    let role = |name: &str, superuser: bool| HuntPrivilegedLogins {
        role_name: name.into(),
        superuser,
        bypass_rls: !superuser,
        is_current: false,
    };
    let found = privileged_logins(&[role("admin", true), role("reporting", false)]);
    assert_eq!(
        judged(&found),
        [
            ("security.privileged_login", Severity::High, Kind::Fact),
            ("security.privileged_login", Severity::High, Kind::Fact),
        ]
    );
    assert_eq!(found[0].title, "Superuser that can log in");
    assert_eq!(
        found[1].title,
        "Role bypassing row-level security that can log in"
    );
    assert_eq!(evidence(&found[1], "bypassrls"), "true");
}

#[test]
fn grants_to_public_are_medium_to_read_and_high_to_write() {
    let grants = |writes: bool, by_privilege: &str| HuntPublicGrants {
        schema_name: "app".into(),
        writes,
        by_privilege: by_privilege.into(),
        objects: 2,
        object_names: "accounts, orders".into(),
        public_schema_usage: false,
    };
    let found = public_grants(&[
        grants(true, "DELETE=1, INSERT=2, SELECT=2"),
        grants(false, "SELECT=2"),
    ]);
    assert_eq!(
        judged(&found),
        [
            ("security.public_grants", Severity::High, Kind::Fact),
            ("security.public_grants", Severity::Medium, Kind::Fact),
        ]
    );
    assert_eq!(
        evidence(&found[0], "by_privilege"),
        "DELETE=1, INSERT=2, SELECT=2"
    );
    assert_eq!(evidence(&found[1], "objects"), "2");
    assert_eq!(evidence(&found[1], "object_names"), "accounts, orders");
    // Not reachable yet, and still found: one GRANT USAGE away.
    assert_eq!(evidence(&found[1], "public_can_use_schema"), "false");
}
