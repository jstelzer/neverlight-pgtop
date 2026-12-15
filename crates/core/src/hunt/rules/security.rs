//! Security: privilege paths a role can take that it shouldn't. Facts:
//! each is a way in, whatever the workload.

use super::fact;
use crate::hunt::{Finding, Severity};
use neverlight_pgtop_queries::queries::hunt::{
    HuntDefinerFunctions, HuntPrivilegedLogins, HuntPublicCreate, HuntPublicGrants,
};

/// SECURITY DEFINER functions with no search_path of their own.
pub fn definer_search_path(rows: &[HuntDefinerFunctions]) -> Vec<Finding> {
    rows.iter()
        .map(|row| {
            fact(
                "security.definer_search_path",
                Severity::High,
                "SECURITY DEFINER function without a search_path",
                format!("function {}", row.function_name),
                &[
                    ("owner", row.owner.clone()),
                    ("owner_is_superuser", row.owner_superuser.to_string()),
                    ("executable_by_public", row.public_execute.to_string()),
                    ("extension", row.extension.clone()),
                ],
                "It runs as its owner but resolves names on the caller's search_path: a caller who can create an object earlier on it (a function, an operator, a table) gets it run with the owner's privileges.",
                "ALTER FUNCTION ... SET search_path = pg_catalog, pg_temp (and schema-qualify what it uses); REVOKE EXECUTE ... FROM PUBLIC unless everyone needs it. An extension's: update it, or report it to its maintainer.",
            )
        })
        .collect()
}

/// Schemas every role can create objects in.
pub fn public_create(rows: &[HuntPublicCreate]) -> Vec<Finding> {
    rows.iter()
        .map(|row| {
            fact(
                "security.public_create",
                Severity::High,
                "Any role can create objects in a schema",
                format!("schema {}", row.schema_name),
                &[
                    ("owner", row.owner.clone()),
                    ("grant", "CREATE to PUBLIC".to_string()),
                ],
                "Any role can put a function, operator or table there that shadows the one another role's queries mean, and have it run as that role.",
                "REVOKE CREATE ON SCHEMA ... FROM PUBLIC; grant CREATE to the roles that own objects there.",
            )
        })
        .collect()
}

/// Roles that log in with SUPERUSER or BYPASSRLS.
pub fn privileged_logins(rows: &[HuntPrivilegedLogins]) -> Vec<Finding> {
    rows.iter()
        .map(|row| {
            let (title, risk) = if row.superuser {
                (
                    "Superuser that can log in",
                    "Its credentials are the whole cluster: every check is skipped for it, and it can run code on the server's host (COPY ... PROGRAM, untrusted languages).",
                )
            } else {
                (
                    "Role bypassing row-level security that can log in",
                    "Row-level security policies don't apply to it: everything it can SELECT, it reads in full.",
                )
            };
            fact(
                "security.privileged_login",
                Severity::High,
                title,
                format!("role {}", row.role_name),
                &[
                    ("superuser", row.superuser.to_string()),
                    ("bypassrls", row.bypass_rls.to_string()),
                    ("is_this_session", row.is_current.to_string()),
                ],
                risk,
                "Use it only where needed: ALTER ROLE ... NOSUPERUSER / NOBYPASSRLS, or NOLOGIN with SET ROLE from a login role that's granted it.",
            )
        })
        .collect()
}

/// Tables, views and sequences granted to PUBLIC: one finding a schema,
/// high if any grant writes, else medium. Every object is named and each privilege
/// counted, so the aggregate loses nothing; whether PUBLIC can use the
/// schema, without which the grants reach no one yet, is evidence, not a
/// reason to pass: one GRANT USAGE away.
pub fn public_grants(rows: &[HuntPublicGrants]) -> Vec<Finding> {
    rows.iter()
        .map(|row| {
            let evidence = [
                ("by_privilege", row.by_privilege.clone()),
                ("objects", row.objects.to_string()),
                ("object_names", row.object_names.clone()),
                (
                    "public_can_use_schema",
                    row.public_schema_usage.to_string(),
                ),
            ];
            let object = format!("schema {}", row.schema_name);
            if row.writes {
                fact(
                    "security.public_grants",
                    Severity::High,
                    "Every role can change data",
                    object,
                    &evidence,
                    "Any role that can connect, including ones made for something else, can change or lock these objects.",
                    "REVOKE ... FROM PUBLIC on them, and grant what's needed to the roles that need it.",
                )
            } else {
                fact(
                    "security.public_grants",
                    Severity::Medium,
                    "Every role can read data",
                    object,
                    &evidence,
                    "Any role that can connect, including ones made for something else, reads these objects.",
                    "If that isn't intended, REVOKE ... FROM PUBLIC on them and grant reads to the roles that need them.",
                )
            }
        })
        .collect()
}
