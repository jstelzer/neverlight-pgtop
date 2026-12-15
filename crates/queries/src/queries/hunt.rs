// This file was generated with `cornucopia`. Do not modify.

use crate::types::FieldMetadata;
#[derive(Debug, Clone, PartialEq)]
pub struct HuntContext {
    pub server_version: String,
    pub database: String,
    pub in_recovery: bool,
}
pub struct HuntContextBorrowed<'a> {
    pub server_version: &'a str,
    pub database: &'a str,
    pub in_recovery: bool,
}
impl<'a> From<HuntContextBorrowed<'a>> for HuntContext {
    fn from(
        HuntContextBorrowed {
            server_version,
            database,
            in_recovery,
        }: HuntContextBorrowed<'a>,
    ) -> Self {
        Self {
            server_version: server_version.into(),
            database: database.into(),
            in_recovery,
        }
    }
}
impl HuntContext {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "server_version",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "database",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "in_recovery",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntSlots {
    pub slot_name: String,
    pub slot_type: String,
    pub active: bool,
    pub wal_status: String,
    pub retained_bytes: i64,
    pub keep_limit_mb: i64,
}
pub struct HuntSlotsBorrowed<'a> {
    pub slot_name: &'a str,
    pub slot_type: &'a str,
    pub active: bool,
    pub wal_status: &'a str,
    pub retained_bytes: i64,
    pub keep_limit_mb: i64,
}
impl<'a> From<HuntSlotsBorrowed<'a>> for HuntSlots {
    fn from(
        HuntSlotsBorrowed {
            slot_name,
            slot_type,
            active,
            wal_status,
            retained_bytes,
            keep_limit_mb,
        }: HuntSlotsBorrowed<'a>,
    ) -> Self {
        Self {
            slot_name: slot_name.into(),
            slot_type: slot_type.into(),
            active,
            wal_status: wal_status.into(),
            retained_bytes,
            keep_limit_mb,
        }
    }
}
impl HuntSlots {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "slot_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "slot_type",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "active",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "wal_status",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "retained_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "keep_limit_mb",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntArchiver {
    pub archive_mode: String,
    pub failed_count: i64,
    pub failing: bool,
    pub last_failed_wal: String,
}
pub struct HuntArchiverBorrowed<'a> {
    pub archive_mode: &'a str,
    pub failed_count: i64,
    pub failing: bool,
    pub last_failed_wal: &'a str,
}
impl<'a> From<HuntArchiverBorrowed<'a>> for HuntArchiver {
    fn from(
        HuntArchiverBorrowed {
            archive_mode,
            failed_count,
            failing,
            last_failed_wal,
        }: HuntArchiverBorrowed<'a>,
    ) -> Self {
        Self {
            archive_mode: archive_mode.into(),
            failed_count,
            failing,
            last_failed_wal: last_failed_wal.into(),
        }
    }
}
impl HuntArchiver {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "archive_mode",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "failed_count",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "failing",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "last_failed_wal",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntWraparound {
    pub kind: String,
    pub name: String,
    pub xid_age: i64,
    pub mxid_age: i64,
    pub freeze_max: i64,
    pub mxid_freeze_max: i64,
}
pub struct HuntWraparoundBorrowed<'a> {
    pub kind: &'a str,
    pub name: &'a str,
    pub xid_age: i64,
    pub mxid_age: i64,
    pub freeze_max: i64,
    pub mxid_freeze_max: i64,
}
impl<'a> From<HuntWraparoundBorrowed<'a>> for HuntWraparound {
    fn from(
        HuntWraparoundBorrowed {
            kind,
            name,
            xid_age,
            mxid_age,
            freeze_max,
            mxid_freeze_max,
        }: HuntWraparoundBorrowed<'a>,
    ) -> Self {
        Self {
            kind: kind.into(),
            name: name.into(),
            xid_age,
            mxid_age,
            freeze_max,
            mxid_freeze_max,
        }
    }
}
impl HuntWraparound {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "kind",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "xid_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "mxid_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "freeze_max",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "mxid_freeze_max",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntPrepared {
    pub gid: String,
    pub owner: String,
    pub database: String,
    pub age_seconds: f64,
    pub xid_age: i64,
}
pub struct HuntPreparedBorrowed<'a> {
    pub gid: &'a str,
    pub owner: &'a str,
    pub database: &'a str,
    pub age_seconds: f64,
    pub xid_age: i64,
}
impl<'a> From<HuntPreparedBorrowed<'a>> for HuntPrepared {
    fn from(
        HuntPreparedBorrowed {
            gid,
            owner,
            database,
            age_seconds,
            xid_age,
        }: HuntPreparedBorrowed<'a>,
    ) -> Self {
        Self {
            gid: gid.into(),
            owner: owner.into(),
            database: database.into(),
            age_seconds,
            xid_age,
        }
    }
}
impl HuntPrepared {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "gid",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "owner",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "database",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "age_seconds",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "xid_age",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntSettings {
    pub fsync: String,
    pub full_page_writes: String,
    pub synchronous_commit: String,
    pub autovacuum: String,
    pub track_counts: String,
}
pub struct HuntSettingsBorrowed<'a> {
    pub fsync: &'a str,
    pub full_page_writes: &'a str,
    pub synchronous_commit: &'a str,
    pub autovacuum: &'a str,
    pub track_counts: &'a str,
}
impl<'a> From<HuntSettingsBorrowed<'a>> for HuntSettings {
    fn from(
        HuntSettingsBorrowed {
            fsync,
            full_page_writes,
            synchronous_commit,
            autovacuum,
            track_counts,
        }: HuntSettingsBorrowed<'a>,
    ) -> Self {
        Self {
            fsync: fsync.into(),
            full_page_writes: full_page_writes.into(),
            synchronous_commit: synchronous_commit.into(),
            autovacuum: autovacuum.into(),
            track_counts: track_counts.into(),
        }
    }
}
impl HuntSettings {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "fsync",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "full_page_writes",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "synchronous_commit",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "autovacuum",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "track_counts",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntAutovacuumOff {
    pub table_name: String,
    pub part: String,
}
pub struct HuntAutovacuumOffBorrowed<'a> {
    pub table_name: &'a str,
    pub part: &'a str,
}
impl<'a> From<HuntAutovacuumOffBorrowed<'a>> for HuntAutovacuumOff {
    fn from(HuntAutovacuumOffBorrowed { table_name, part }: HuntAutovacuumOffBorrowed<'a>) -> Self {
        Self {
            table_name: table_name.into(),
            part: part.into(),
        }
    }
}
impl HuntAutovacuumOff {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "part",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntFkUnindexed {
    pub constraint_name: String,
    pub table_name: String,
    pub referenced_table: String,
    pub columns: String,
    pub table_bytes: i64,
    pub referenced_changes: i64,
}
pub struct HuntFkUnindexedBorrowed<'a> {
    pub constraint_name: &'a str,
    pub table_name: &'a str,
    pub referenced_table: &'a str,
    pub columns: &'a str,
    pub table_bytes: i64,
    pub referenced_changes: i64,
}
impl<'a> From<HuntFkUnindexedBorrowed<'a>> for HuntFkUnindexed {
    fn from(
        HuntFkUnindexedBorrowed {
            constraint_name,
            table_name,
            referenced_table,
            columns,
            table_bytes,
            referenced_changes,
        }: HuntFkUnindexedBorrowed<'a>,
    ) -> Self {
        Self {
            constraint_name: constraint_name.into(),
            table_name: table_name.into(),
            referenced_table: referenced_table.into(),
            columns: columns.into(),
            table_bytes,
            referenced_changes,
        }
    }
}
impl HuntFkUnindexed {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "constraint_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "referenced_table",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "columns",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "table_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "referenced_changes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntIndexOverlap {
    pub overlap: String,
    pub table_name: String,
    pub dropped: String,
    pub kept: String,
    pub dropped_definition: String,
    pub kept_definition: String,
    pub dropped_bytes: i64,
    pub dropped_scans: i64,
    pub dropped_constrained: bool,
}
pub struct HuntIndexOverlapBorrowed<'a> {
    pub overlap: &'a str,
    pub table_name: &'a str,
    pub dropped: &'a str,
    pub kept: &'a str,
    pub dropped_definition: &'a str,
    pub kept_definition: &'a str,
    pub dropped_bytes: i64,
    pub dropped_scans: i64,
    pub dropped_constrained: bool,
}
impl<'a> From<HuntIndexOverlapBorrowed<'a>> for HuntIndexOverlap {
    fn from(
        HuntIndexOverlapBorrowed {
            overlap,
            table_name,
            dropped,
            kept,
            dropped_definition,
            kept_definition,
            dropped_bytes,
            dropped_scans,
            dropped_constrained,
        }: HuntIndexOverlapBorrowed<'a>,
    ) -> Self {
        Self {
            overlap: overlap.into(),
            table_name: table_name.into(),
            dropped: dropped.into(),
            kept: kept.into(),
            dropped_definition: dropped_definition.into(),
            kept_definition: kept_definition.into(),
            dropped_bytes,
            dropped_scans,
            dropped_constrained,
        }
    }
}
impl HuntIndexOverlap {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "overlap",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "dropped",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "kept",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "dropped_definition",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "kept_definition",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "dropped_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "dropped_scans",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "dropped_constrained",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntAutovacuumThresholds {
    pub table_name: String,
    pub options: String,
    pub live_rows: f64,
    pub dead_rows: i64,
    pub changed_since_analyze: i64,
    pub vacuum_threshold: f64,
    pub vacuum_scale_factor: f64,
    pub analyze_threshold: f64,
    pub analyze_scale_factor: f64,
    pub insert_threshold: f64,
    pub default_vacuum_threshold: f64,
    pub default_vacuum_scale_factor: f64,
    pub default_analyze_threshold: f64,
    pub default_analyze_scale_factor: f64,
}
pub struct HuntAutovacuumThresholdsBorrowed<'a> {
    pub table_name: &'a str,
    pub options: &'a str,
    pub live_rows: f64,
    pub dead_rows: i64,
    pub changed_since_analyze: i64,
    pub vacuum_threshold: f64,
    pub vacuum_scale_factor: f64,
    pub analyze_threshold: f64,
    pub analyze_scale_factor: f64,
    pub insert_threshold: f64,
    pub default_vacuum_threshold: f64,
    pub default_vacuum_scale_factor: f64,
    pub default_analyze_threshold: f64,
    pub default_analyze_scale_factor: f64,
}
impl<'a> From<HuntAutovacuumThresholdsBorrowed<'a>> for HuntAutovacuumThresholds {
    fn from(
        HuntAutovacuumThresholdsBorrowed {
            table_name,
            options,
            live_rows,
            dead_rows,
            changed_since_analyze,
            vacuum_threshold,
            vacuum_scale_factor,
            analyze_threshold,
            analyze_scale_factor,
            insert_threshold,
            default_vacuum_threshold,
            default_vacuum_scale_factor,
            default_analyze_threshold,
            default_analyze_scale_factor,
        }: HuntAutovacuumThresholdsBorrowed<'a>,
    ) -> Self {
        Self {
            table_name: table_name.into(),
            options: options.into(),
            live_rows,
            dead_rows,
            changed_since_analyze,
            vacuum_threshold,
            vacuum_scale_factor,
            analyze_threshold,
            analyze_scale_factor,
            insert_threshold,
            default_vacuum_threshold,
            default_vacuum_scale_factor,
            default_analyze_threshold,
            default_analyze_scale_factor,
        }
    }
}
impl HuntAutovacuumThresholds {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "table_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "options",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "live_rows",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "dead_rows",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "changed_since_analyze",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "vacuum_threshold",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "vacuum_scale_factor",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "analyze_threshold",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "analyze_scale_factor",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "insert_threshold",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "default_vacuum_threshold",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "default_vacuum_scale_factor",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "default_analyze_threshold",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "default_analyze_scale_factor",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntDefinerFunctions {
    pub function_name: String,
    pub owner: String,
    pub owner_superuser: bool,
    pub public_execute: bool,
    pub extension: String,
}
pub struct HuntDefinerFunctionsBorrowed<'a> {
    pub function_name: &'a str,
    pub owner: &'a str,
    pub owner_superuser: bool,
    pub public_execute: bool,
    pub extension: &'a str,
}
impl<'a> From<HuntDefinerFunctionsBorrowed<'a>> for HuntDefinerFunctions {
    fn from(
        HuntDefinerFunctionsBorrowed {
            function_name,
            owner,
            owner_superuser,
            public_execute,
            extension,
        }: HuntDefinerFunctionsBorrowed<'a>,
    ) -> Self {
        Self {
            function_name: function_name.into(),
            owner: owner.into(),
            owner_superuser,
            public_execute,
            extension: extension.into(),
        }
    }
}
impl HuntDefinerFunctions {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "function_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "owner",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "owner_superuser",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "public_execute",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "extension",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntPublicCreate {
    pub schema_name: String,
    pub owner: String,
}
pub struct HuntPublicCreateBorrowed<'a> {
    pub schema_name: &'a str,
    pub owner: &'a str,
}
impl<'a> From<HuntPublicCreateBorrowed<'a>> for HuntPublicCreate {
    fn from(HuntPublicCreateBorrowed { schema_name, owner }: HuntPublicCreateBorrowed<'a>) -> Self {
        Self {
            schema_name: schema_name.into(),
            owner: owner.into(),
        }
    }
}
impl HuntPublicCreate {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "schema_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "owner",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntPrivilegedLogins {
    pub role_name: String,
    pub superuser: bool,
    pub bypass_rls: bool,
    pub is_current: bool,
}
pub struct HuntPrivilegedLoginsBorrowed<'a> {
    pub role_name: &'a str,
    pub superuser: bool,
    pub bypass_rls: bool,
    pub is_current: bool,
}
impl<'a> From<HuntPrivilegedLoginsBorrowed<'a>> for HuntPrivilegedLogins {
    fn from(
        HuntPrivilegedLoginsBorrowed {
            role_name,
            superuser,
            bypass_rls,
            is_current,
        }: HuntPrivilegedLoginsBorrowed<'a>,
    ) -> Self {
        Self {
            role_name: role_name.into(),
            superuser,
            bypass_rls,
            is_current,
        }
    }
}
impl HuntPrivilegedLogins {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "role_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "superuser",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "bypass_rls",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "is_current",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntPublicGrants {
    pub schema_name: String,
    pub writes: bool,
    pub by_privilege: String,
    pub objects: i64,
    pub object_names: String,
    pub public_schema_usage: bool,
}
pub struct HuntPublicGrantsBorrowed<'a> {
    pub schema_name: &'a str,
    pub writes: bool,
    pub by_privilege: &'a str,
    pub objects: i64,
    pub object_names: &'a str,
    pub public_schema_usage: bool,
}
impl<'a> From<HuntPublicGrantsBorrowed<'a>> for HuntPublicGrants {
    fn from(
        HuntPublicGrantsBorrowed {
            schema_name,
            writes,
            by_privilege,
            objects,
            object_names,
            public_schema_usage,
        }: HuntPublicGrantsBorrowed<'a>,
    ) -> Self {
        Self {
            schema_name: schema_name.into(),
            writes,
            by_privilege: by_privilege.into(),
            objects,
            object_names: object_names.into(),
            public_schema_usage,
        }
    }
}
impl HuntPublicGrants {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "schema_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "writes",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "by_privilege",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "objects",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "object_names",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "public_schema_usage",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntCheckpoints {
    pub timed: i64,
    pub requested: i64,
    pub since: String,
    pub max_wal_size: String,
    pub checkpoint_timeout: String,
}
pub struct HuntCheckpointsBorrowed<'a> {
    pub timed: i64,
    pub requested: i64,
    pub since: &'a str,
    pub max_wal_size: &'a str,
    pub checkpoint_timeout: &'a str,
}
impl<'a> From<HuntCheckpointsBorrowed<'a>> for HuntCheckpoints {
    fn from(
        HuntCheckpointsBorrowed {
            timed,
            requested,
            since,
            max_wal_size,
            checkpoint_timeout,
        }: HuntCheckpointsBorrowed<'a>,
    ) -> Self {
        Self {
            timed,
            requested,
            since: since.into(),
            max_wal_size: max_wal_size.into(),
            checkpoint_timeout: checkpoint_timeout.into(),
        }
    }
}
impl HuntCheckpoints {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "timed",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "requested",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "since",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "max_wal_size",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "checkpoint_timeout",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntTempFiles {
    pub database_name: String,
    pub temp_files: i64,
    pub temp_bytes: i64,
    pub window_known: bool,
    pub window_seconds: f64,
    pub since: String,
    pub work_mem: String,
    pub log_temp_files: String,
}
pub struct HuntTempFilesBorrowed<'a> {
    pub database_name: &'a str,
    pub temp_files: i64,
    pub temp_bytes: i64,
    pub window_known: bool,
    pub window_seconds: f64,
    pub since: &'a str,
    pub work_mem: &'a str,
    pub log_temp_files: &'a str,
}
impl<'a> From<HuntTempFilesBorrowed<'a>> for HuntTempFiles {
    fn from(
        HuntTempFilesBorrowed {
            database_name,
            temp_files,
            temp_bytes,
            window_known,
            window_seconds,
            since,
            work_mem,
            log_temp_files,
        }: HuntTempFilesBorrowed<'a>,
    ) -> Self {
        Self {
            database_name: database_name.into(),
            temp_files,
            temp_bytes,
            window_known,
            window_seconds,
            since: since.into(),
            work_mem: work_mem.into(),
            log_temp_files: log_temp_files.into(),
        }
    }
}
impl HuntTempFiles {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "database_name",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "temp_files",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "temp_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "window_known",
                rust_type: "bool",
                pg_type: "pg_catalog.bool",
            },
            FieldMetadata {
                name: "window_seconds",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "since",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "work_mem",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "log_temp_files",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct HuntMemory {
    pub work_mem_bytes: i64,
    pub work_mem: String,
    pub hash_mem_multiplier: f64,
    pub max_connections: i64,
    pub shared_buffers_bytes: i64,
    pub shared_buffers: String,
}
pub struct HuntMemoryBorrowed<'a> {
    pub work_mem_bytes: i64,
    pub work_mem: &'a str,
    pub hash_mem_multiplier: f64,
    pub max_connections: i64,
    pub shared_buffers_bytes: i64,
    pub shared_buffers: &'a str,
}
impl<'a> From<HuntMemoryBorrowed<'a>> for HuntMemory {
    fn from(
        HuntMemoryBorrowed {
            work_mem_bytes,
            work_mem,
            hash_mem_multiplier,
            max_connections,
            shared_buffers_bytes,
            shared_buffers,
        }: HuntMemoryBorrowed<'a>,
    ) -> Self {
        Self {
            work_mem_bytes,
            work_mem: work_mem.into(),
            hash_mem_multiplier,
            max_connections,
            shared_buffers_bytes,
            shared_buffers: shared_buffers.into(),
        }
    }
}
impl HuntMemory {
    pub fn field_metadata() -> &'static [FieldMetadata] {
        &[
            FieldMetadata {
                name: "work_mem_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "work_mem",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
            FieldMetadata {
                name: "hash_mem_multiplier",
                rust_type: "f64",
                pg_type: "pg_catalog.float8",
            },
            FieldMetadata {
                name: "max_connections",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "shared_buffers_bytes",
                rust_type: "i64",
                pg_type: "pg_catalog.int8",
            },
            FieldMetadata {
                name: "shared_buffers",
                rust_type: "String",
                pg_type: "pg_catalog.text",
            },
        ]
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct HuntContextQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntContextBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntContextBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntContextQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntContextBorrowed) -> R,
    ) -> HuntContextQuery<'c, 'a, 's, C, R, N> {
        HuntContextQuery {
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
pub struct HuntSlotsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntSlotsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntSlotsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntSlotsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(HuntSlotsBorrowed) -> R) -> HuntSlotsQuery<'c, 'a, 's, C, R, N> {
        HuntSlotsQuery {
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
pub struct HuntArchiverQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntArchiverBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntArchiverBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntArchiverQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntArchiverBorrowed) -> R,
    ) -> HuntArchiverQuery<'c, 'a, 's, C, R, N> {
        HuntArchiverQuery {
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
pub struct HuntWraparoundQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntWraparoundBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntWraparoundBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntWraparoundQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntWraparoundBorrowed) -> R,
    ) -> HuntWraparoundQuery<'c, 'a, 's, C, R, N> {
        HuntWraparoundQuery {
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
pub struct HuntPreparedQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntPreparedBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntPreparedBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntPreparedQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntPreparedBorrowed) -> R,
    ) -> HuntPreparedQuery<'c, 'a, 's, C, R, N> {
        HuntPreparedQuery {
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
pub struct I64Query<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<i64, tokio_postgres::Error>,
    mapper: fn(i64) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> I64Query<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(i64) -> R) -> I64Query<'c, 'a, 's, C, R, N> {
        I64Query {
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
pub struct HuntSettingsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntSettingsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntSettingsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntSettingsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntSettingsBorrowed) -> R,
    ) -> HuntSettingsQuery<'c, 'a, 's, C, R, N> {
        HuntSettingsQuery {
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
pub struct HuntAutovacuumOffQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntAutovacuumOffBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntAutovacuumOffBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntAutovacuumOffQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntAutovacuumOffBorrowed) -> R,
    ) -> HuntAutovacuumOffQuery<'c, 'a, 's, C, R, N> {
        HuntAutovacuumOffQuery {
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
pub struct HuntFkUnindexedQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntFkUnindexedBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntFkUnindexedBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntFkUnindexedQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntFkUnindexedBorrowed) -> R,
    ) -> HuntFkUnindexedQuery<'c, 'a, 's, C, R, N> {
        HuntFkUnindexedQuery {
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
pub struct HuntIndexOverlapQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntIndexOverlapBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntIndexOverlapBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntIndexOverlapQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntIndexOverlapBorrowed) -> R,
    ) -> HuntIndexOverlapQuery<'c, 'a, 's, C, R, N> {
        HuntIndexOverlapQuery {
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
pub struct HuntAutovacuumThresholdsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<HuntAutovacuumThresholdsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntAutovacuumThresholdsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntAutovacuumThresholdsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntAutovacuumThresholdsBorrowed) -> R,
    ) -> HuntAutovacuumThresholdsQuery<'c, 'a, 's, C, R, N> {
        HuntAutovacuumThresholdsQuery {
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
pub struct HuntDefinerFunctionsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<HuntDefinerFunctionsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntDefinerFunctionsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntDefinerFunctionsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntDefinerFunctionsBorrowed) -> R,
    ) -> HuntDefinerFunctionsQuery<'c, 'a, 's, C, R, N> {
        HuntDefinerFunctionsQuery {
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
pub struct HuntPublicCreateQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntPublicCreateBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntPublicCreateBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntPublicCreateQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntPublicCreateBorrowed) -> R,
    ) -> HuntPublicCreateQuery<'c, 'a, 's, C, R, N> {
        HuntPublicCreateQuery {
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
pub struct HuntPrivilegedLoginsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<HuntPrivilegedLoginsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntPrivilegedLoginsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntPrivilegedLoginsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntPrivilegedLoginsBorrowed) -> R,
    ) -> HuntPrivilegedLoginsQuery<'c, 'a, 's, C, R, N> {
        HuntPrivilegedLoginsQuery {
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
pub struct HuntPublicGrantsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntPublicGrantsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntPublicGrantsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntPublicGrantsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntPublicGrantsBorrowed) -> R,
    ) -> HuntPublicGrantsQuery<'c, 'a, 's, C, R, N> {
        HuntPublicGrantsQuery {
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
pub struct HuntCheckpointsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntCheckpointsBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntCheckpointsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntCheckpointsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntCheckpointsBorrowed) -> R,
    ) -> HuntCheckpointsQuery<'c, 'a, 's, C, R, N> {
        HuntCheckpointsQuery {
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
pub struct HuntTempFilesQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntTempFilesBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntTempFilesBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntTempFilesQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntTempFilesBorrowed) -> R,
    ) -> HuntTempFilesQuery<'c, 'a, 's, C, R, N> {
        HuntTempFilesQuery {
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
pub struct HuntMemoryQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<HuntMemoryBorrowed, tokio_postgres::Error>,
    mapper: fn(HuntMemoryBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> HuntMemoryQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(HuntMemoryBorrowed) -> R,
    ) -> HuntMemoryQuery<'c, 'a, 's, C, R, N> {
        HuntMemoryQuery {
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
pub struct HuntContextStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_context() -> HuntContextStmt {
    HuntContextStmt(
        "SELECT current_setting('server_version') AS server_version, current_database()::text AS database, pg_is_in_recovery() AS in_recovery",
        None,
    )
}
impl HuntContextStmt {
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
    ) -> HuntContextQuery<'c, 'a, 's, C, HuntContext, 0> {
        HuntContextQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntContextBorrowed, tokio_postgres::Error> {
                    Ok(HuntContextBorrowed {
                        server_version: row.try_get(0)?,
                        database: row.try_get(1)?,
                        in_recovery: row.try_get(2)?,
                    })
                },
            mapper: |it| HuntContext::from(it),
        }
    }
}
pub struct HuntSlotsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_slots() -> HuntSlotsStmt {
    HuntSlotsStmt(
        "SELECT slot_name::text AS slot_name, slot_type, active, COALESCE(wal_status, '') AS wal_status, COALESCE(pg_wal_lsn_diff( CASE WHEN pg_is_in_recovery() THEN pg_last_wal_receive_lsn() ELSE pg_current_wal_lsn() END, restart_lsn), 0)::bigint AS retained_bytes, (SELECT setting::bigint FROM pg_settings WHERE name = 'max_slot_wal_keep_size') AS keep_limit_mb FROM pg_replication_slots ORDER BY slot_name",
        None,
    )
}
impl HuntSlotsStmt {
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
    ) -> HuntSlotsQuery<'c, 'a, 's, C, HuntSlots, 0> {
        HuntSlotsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntSlotsBorrowed, tokio_postgres::Error> {
                    Ok(HuntSlotsBorrowed {
                        slot_name: row.try_get(0)?,
                        slot_type: row.try_get(1)?,
                        active: row.try_get(2)?,
                        wal_status: row.try_get(3)?,
                        retained_bytes: row.try_get(4)?,
                        keep_limit_mb: row.try_get(5)?,
                    })
                },
            mapper: |it| HuntSlots::from(it),
        }
    }
}
pub struct HuntArchiverStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_archiver() -> HuntArchiverStmt {
    HuntArchiverStmt(
        "SELECT current_setting('archive_mode') AS archive_mode, failed_count, (last_failed_time IS NOT NULL AND (last_archived_time IS NULL OR last_failed_time > last_archived_time)) AS failing, COALESCE(last_failed_wal, '') AS last_failed_wal FROM pg_stat_archiver",
        None,
    )
}
impl HuntArchiverStmt {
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
    ) -> HuntArchiverQuery<'c, 'a, 's, C, HuntArchiver, 0> {
        HuntArchiverQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntArchiverBorrowed, tokio_postgres::Error> {
                    Ok(HuntArchiverBorrowed {
                        archive_mode: row.try_get(0)?,
                        failed_count: row.try_get(1)?,
                        failing: row.try_get(2)?,
                        last_failed_wal: row.try_get(3)?,
                    })
                },
            mapper: |it| HuntArchiver::from(it),
        }
    }
}
pub struct HuntWraparoundStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_wraparound() -> HuntWraparoundStmt {
    HuntWraparoundStmt(
        "WITH objects AS ( SELECT 'database' AS kind, datname::text AS name, age(datfrozenxid)::bigint AS xid_age, mxid_age(datminmxid)::bigint AS mxid_age FROM pg_database WHERE datallowconn UNION ALL SELECT * FROM ( SELECT 'table', (n.nspname || '.' || c.relname)::text, age(c.relfrozenxid)::bigint, mxid_age(c.relminmxid)::bigint FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind IN ('r', 'm', 't') ORDER BY age(c.relfrozenxid) DESC LIMIT 10 ) oldest_tables ) SELECT kind, name, xid_age, mxid_age, current_setting('autovacuum_freeze_max_age')::bigint AS freeze_max, current_setting('autovacuum_multixact_freeze_max_age')::bigint AS mxid_freeze_max FROM objects ORDER BY xid_age DESC",
        None,
    )
}
impl HuntWraparoundStmt {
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
    ) -> HuntWraparoundQuery<'c, 'a, 's, C, HuntWraparound, 0> {
        HuntWraparoundQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntWraparoundBorrowed, tokio_postgres::Error> {
                Ok(HuntWraparoundBorrowed {
                    kind: row.try_get(0)?,
                    name: row.try_get(1)?,
                    xid_age: row.try_get(2)?,
                    mxid_age: row.try_get(3)?,
                    freeze_max: row.try_get(4)?,
                    mxid_freeze_max: row.try_get(5)?,
                })
            },
            mapper: |it| HuntWraparound::from(it),
        }
    }
}
pub struct HuntPreparedStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_prepared() -> HuntPreparedStmt {
    HuntPreparedStmt(
        "SELECT gid, owner::text AS owner, database::text AS database, EXTRACT(EPOCH FROM now() - prepared)::float8 AS age_seconds, age(transaction)::bigint AS xid_age FROM pg_prepared_xacts ORDER BY prepared",
        None,
    )
}
impl HuntPreparedStmt {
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
    ) -> HuntPreparedQuery<'c, 'a, 's, C, HuntPrepared, 0> {
        HuntPreparedQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntPreparedBorrowed, tokio_postgres::Error> {
                    Ok(HuntPreparedBorrowed {
                        gid: row.try_get(0)?,
                        owner: row.try_get(1)?,
                        database: row.try_get(2)?,
                        age_seconds: row.try_get(3)?,
                        xid_age: row.try_get(4)?,
                    })
                },
            mapper: |it| HuntPrepared::from(it),
        }
    }
}
pub struct HuntUnreadableSequencesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_unreadable_sequences() -> HuntUnreadableSequencesStmt {
    HuntUnreadableSequencesStmt(
        "SELECT count(*)::bigint AS unreadable FROM pg_class c WHERE CASE WHEN c.relkind = 'S' THEN NOT has_sequence_privilege(c.oid, 'SELECT, USAGE') ELSE false END",
        None,
    )
}
impl HuntUnreadableSequencesStmt {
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
    ) -> I64Query<'c, 'a, 's, C, i64, 0> {
        I64Query {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row| Ok(row.try_get(0)?),
            mapper: |it| it,
        }
    }
}
pub struct HuntSettingsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_settings() -> HuntSettingsStmt {
    HuntSettingsStmt(
        "SELECT current_setting('fsync') AS fsync, current_setting('full_page_writes') AS full_page_writes, current_setting('synchronous_commit') AS synchronous_commit, current_setting('autovacuum') AS autovacuum, current_setting('track_counts') AS track_counts",
        None,
    )
}
impl HuntSettingsStmt {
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
    ) -> HuntSettingsQuery<'c, 'a, 's, C, HuntSettings, 0> {
        HuntSettingsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntSettingsBorrowed, tokio_postgres::Error> {
                    Ok(HuntSettingsBorrowed {
                        fsync: row.try_get(0)?,
                        full_page_writes: row.try_get(1)?,
                        synchronous_commit: row.try_get(2)?,
                        autovacuum: row.try_get(3)?,
                        track_counts: row.try_get(4)?,
                    })
                },
            mapper: |it| HuntSettings::from(it),
        }
    }
}
pub struct HuntAutovacuumOffStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_autovacuum_off() -> HuntAutovacuumOffStmt {
    HuntAutovacuumOffStmt(
        "SELECT (n.nspname || '.' || c.relname)::text AS table_name, CASE WHEN 'autovacuum_enabled=false' = ANY (c.reloptions) THEN 'table' ELSE 'toast' END AS part FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind IN ('r', 'm') AND ('autovacuum_enabled=false' = ANY (c.reloptions) OR EXISTS (SELECT 1 FROM pg_class t WHERE t.oid = c.reltoastrelid AND 'autovacuum_enabled=false' = ANY (t.reloptions)) OR 'toast.autovacuum_enabled=false' = ANY (c.reloptions)) ORDER BY table_name",
        None,
    )
}
impl HuntAutovacuumOffStmt {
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
    ) -> HuntAutovacuumOffQuery<'c, 'a, 's, C, HuntAutovacuumOff, 0> {
        HuntAutovacuumOffQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntAutovacuumOffBorrowed, tokio_postgres::Error> {
                Ok(HuntAutovacuumOffBorrowed {
                    table_name: row.try_get(0)?,
                    part: row.try_get(1)?,
                })
            },
            mapper: |it| HuntAutovacuumOff::from(it),
        }
    }
}
pub struct HuntFkUnindexedStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_fk_unindexed() -> HuntFkUnindexedStmt {
    HuntFkUnindexedStmt(
        "WITH fk AS ( SELECT c.conname, c.conrelid, c.confrelid, c.conkey, (SELECT array_agg(k ORDER BY k) FROM unnest(c.conkey) k) AS keys FROM pg_constraint c JOIN pg_class r ON r.oid = c.conrelid JOIN pg_namespace n ON n.oid = r.relnamespace WHERE c.contype = 'f' AND c.conparentid = 0 AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_toast' ) SELECT fk.conname::text AS constraint_name, fk.conrelid::regclass::text AS table_name, fk.confrelid::regclass::text AS referenced_table, (SELECT string_agg(a.attname::text, ', ' ORDER BY k.ord) FROM unnest(fk.conkey) WITH ORDINALITY AS k(attnum, ord) JOIN pg_attribute a ON a.attrelid = fk.conrelid AND a.attnum = k.attnum) AS columns, COALESCE((SELECT sum(pg_table_size(p.relid)) FROM pg_partition_tree(fk.conrelid) p WHERE p.isleaf), pg_table_size(fk.conrelid))::bigint AS table_bytes, COALESCE((SELECT sum(s.n_tup_upd + s.n_tup_del) FROM pg_partition_tree(fk.confrelid) p JOIN pg_stat_all_tables s ON s.relid = p.relid), (SELECT s.n_tup_upd + s.n_tup_del FROM pg_stat_all_tables s WHERE s.relid = fk.confrelid), 0)::bigint AS referenced_changes FROM fk WHERE NOT EXISTS ( SELECT 1 FROM pg_index i WHERE i.indrelid = fk.conrelid AND i.indisvalid AND i.indpred IS NULL AND i.indnkeyatts >= cardinality(fk.conkey) AND (SELECT array_agg(i.indkey[s] ORDER BY i.indkey[s]) FROM generate_series(0, cardinality(fk.conkey) - 1) s) = fk.keys ) ORDER BY table_bytes DESC, table_name, constraint_name",
        None,
    )
}
impl HuntFkUnindexedStmt {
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
    ) -> HuntFkUnindexedQuery<'c, 'a, 's, C, HuntFkUnindexed, 0> {
        HuntFkUnindexedQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntFkUnindexedBorrowed, tokio_postgres::Error> {
                Ok(HuntFkUnindexedBorrowed {
                    constraint_name: row.try_get(0)?,
                    table_name: row.try_get(1)?,
                    referenced_table: row.try_get(2)?,
                    columns: row.try_get(3)?,
                    table_bytes: row.try_get(4)?,
                    referenced_changes: row.try_get(5)?,
                })
            },
            mapper: |it| HuntFkUnindexed::from(it),
        }
    }
}
pub struct HuntIndexOverlapStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_index_overlap() -> HuntIndexOverlapStmt {
    HuntIndexOverlapStmt(
        "WITH ix AS ( SELECT i.indexrelid, i.indrelid, i.indisunique, i.indisprimary, i.indnkeyatts, i.indnatts, i.indkey, i.indclass, i.indcollation, i.indoption, pg_get_expr(i.indexprs, i.indrelid) AS exprs, pg_get_expr(i.indpred, i.indrelid) AS pred, c.relam, EXISTS (SELECT 1 FROM pg_constraint k WHERE k.conindid = i.indexrelid) AS constrained FROM pg_index i JOIN pg_class c ON c.oid = i.indexrelid JOIN pg_class t ON t.oid = i.indrelid JOIN pg_namespace n ON n.oid = t.relnamespace WHERE i.indisvalid AND i.indislive AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_toast' AND NOT EXISTS (SELECT 1 FROM pg_inherits h WHERE h.inhrelid = i.indexrelid) ), pairs AS ( SELECT 'duplicate' AS overlap, a.*, b.indexrelid AS kept FROM ix a JOIN ix b ON b.indrelid = a.indrelid AND b.indexrelid <> a.indexrelid WHERE a.relam = b.relam AND a.indkey::text = b.indkey::text AND a.indclass::text = b.indclass::text AND a.indcollation::text = b.indcollation::text AND a.indoption::text = b.indoption::text AND a.exprs IS NOT DISTINCT FROM b.exprs AND a.pred IS NOT DISTINCT FROM b.pred AND (a.indisprimary, a.constrained, a.indisunique, b.indexrelid) < (b.indisprimary, b.constrained, b.indisunique, a.indexrelid) UNION ALL SELECT 'prefix', a.*, b.indexrelid FROM ix a JOIN ix b ON b.indrelid = a.indrelid AND b.indexrelid <> a.indexrelid JOIN pg_am am ON am.oid = a.relam AND am.amname = 'btree' WHERE b.relam = a.relam AND NOT a.indisunique AND NOT a.constrained AND a.indnatts = a.indnkeyatts AND a.indnkeyatts < b.indnkeyatts AND a.exprs IS NULL AND b.exprs IS NULL AND a.pred IS NOT DISTINCT FROM b.pred AND NOT EXISTS ( SELECT 1 FROM generate_series(0, a.indnkeyatts - 1) s WHERE a.indkey[s] <> b.indkey[s] OR a.indclass[s] <> b.indclass[s] OR a.indcollation[s] <> b.indcollation[s] OR a.indoption[s] <> b.indoption[s]) ) SELECT p.overlap::text AS overlap, p.indrelid::regclass::text AS table_name, p.indexrelid::regclass::text AS dropped, p.kept::regclass::text AS kept, pg_get_indexdef(p.indexrelid) AS dropped_definition, pg_get_indexdef(p.kept) AS kept_definition, COALESCE((SELECT sum(pg_relation_size(t.relid)) FROM pg_partition_tree(p.indexrelid) t WHERE t.isleaf), pg_relation_size(p.indexrelid))::bigint AS dropped_bytes, COALESCE((SELECT sum(s.idx_scan) FROM pg_partition_tree(p.indexrelid) t JOIN pg_stat_all_indexes s ON s.indexrelid = t.relid), (SELECT s.idx_scan FROM pg_stat_all_indexes s WHERE s.indexrelid = p.indexrelid), 0)::bigint AS dropped_scans, p.constrained AS dropped_constrained FROM pairs p ORDER BY dropped_bytes DESC, table_name, dropped",
        None,
    )
}
impl HuntIndexOverlapStmt {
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
    ) -> HuntIndexOverlapQuery<'c, 'a, 's, C, HuntIndexOverlap, 0> {
        HuntIndexOverlapQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntIndexOverlapBorrowed, tokio_postgres::Error> {
                Ok(HuntIndexOverlapBorrowed {
                    overlap: row.try_get(0)?,
                    table_name: row.try_get(1)?,
                    dropped: row.try_get(2)?,
                    kept: row.try_get(3)?,
                    dropped_definition: row.try_get(4)?,
                    kept_definition: row.try_get(5)?,
                    dropped_bytes: row.try_get(6)?,
                    dropped_scans: row.try_get(7)?,
                    dropped_constrained: row.try_get(8)?,
                })
            },
            mapper: |it| HuntIndexOverlap::from(it),
        }
    }
}
pub struct HuntAutovacuumThresholdsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_autovacuum_thresholds() -> HuntAutovacuumThresholdsStmt {
    HuntAutovacuumThresholdsStmt(
        "WITH t AS ( SELECT c.oid, c.reltuples, c.reloptions, (n.nspname || '.' || c.relname)::text AS table_name FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind IN ('r', 'm') AND EXISTS (SELECT 1 FROM unnest(c.reloptions) o WHERE o ~ '^autovacuum_(vacuum|analyze)_') AND NOT ('autovacuum_enabled=false' = ANY (c.reloptions)) ), o AS ( SELECT t.*, (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o WHERE split_part(o, '=', 1) = 'autovacuum_vacuum_threshold') AS vt, (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o WHERE split_part(o, '=', 1) = 'autovacuum_vacuum_scale_factor') AS vsf, (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o WHERE split_part(o, '=', 1) = 'autovacuum_analyze_threshold') AS at, (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o WHERE split_part(o, '=', 1) = 'autovacuum_analyze_scale_factor') AS asf, (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o WHERE split_part(o, '=', 1) = 'autovacuum_vacuum_insert_threshold') AS it FROM t ) SELECT o.table_name, array_to_string(ARRAY(SELECT x FROM unnest(o.reloptions) x WHERE x ~ '^autovacuum_' ORDER BY x), ', ') AS options, o.reltuples::float8 AS live_rows, COALESCE(s.n_dead_tup, 0)::bigint AS dead_rows, COALESCE(s.n_mod_since_analyze, 0)::bigint AS changed_since_analyze, COALESCE(o.vt, current_setting('autovacuum_vacuum_threshold'))::float8 AS vacuum_threshold, COALESCE(o.vsf, current_setting('autovacuum_vacuum_scale_factor'))::float8 AS vacuum_scale_factor, COALESCE(o.at, current_setting('autovacuum_analyze_threshold'))::float8 AS analyze_threshold, COALESCE(o.asf, current_setting('autovacuum_analyze_scale_factor'))::float8 AS analyze_scale_factor, COALESCE(o.it, current_setting('autovacuum_vacuum_insert_threshold'))::float8 AS insert_threshold, current_setting('autovacuum_vacuum_threshold')::float8 AS default_vacuum_threshold, current_setting('autovacuum_vacuum_scale_factor')::float8 AS default_vacuum_scale_factor, current_setting('autovacuum_analyze_threshold')::float8 AS default_analyze_threshold, current_setting('autovacuum_analyze_scale_factor')::float8 AS default_analyze_scale_factor FROM o LEFT JOIN pg_stat_all_tables s ON s.relid = o.oid ORDER BY o.table_name",
        None,
    )
}
impl HuntAutovacuumThresholdsStmt {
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
    ) -> HuntAutovacuumThresholdsQuery<'c, 'a, 's, C, HuntAutovacuumThresholds, 0> {
        HuntAutovacuumThresholdsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntAutovacuumThresholdsBorrowed, tokio_postgres::Error> {
                Ok(HuntAutovacuumThresholdsBorrowed {
                    table_name: row.try_get(0)?,
                    options: row.try_get(1)?,
                    live_rows: row.try_get(2)?,
                    dead_rows: row.try_get(3)?,
                    changed_since_analyze: row.try_get(4)?,
                    vacuum_threshold: row.try_get(5)?,
                    vacuum_scale_factor: row.try_get(6)?,
                    analyze_threshold: row.try_get(7)?,
                    analyze_scale_factor: row.try_get(8)?,
                    insert_threshold: row.try_get(9)?,
                    default_vacuum_threshold: row.try_get(10)?,
                    default_vacuum_scale_factor: row.try_get(11)?,
                    default_analyze_threshold: row.try_get(12)?,
                    default_analyze_scale_factor: row.try_get(13)?,
                })
            },
            mapper: |it| HuntAutovacuumThresholds::from(it),
        }
    }
}
pub struct HuntDefinerFunctionsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_definer_functions() -> HuntDefinerFunctionsStmt {
    HuntDefinerFunctionsStmt(
        "SELECT (n.nspname || '.' || p.proname || '(' || pg_get_function_identity_arguments(p.oid) || ')') AS function_name, pg_get_userbyid(p.proowner)::text AS owner, COALESCE((SELECT r.rolsuper FROM pg_roles r WHERE r.oid = p.proowner), false) AS owner_superuser, (p.proacl IS NULL OR EXISTS (SELECT 1 FROM aclexplode(p.proacl) a WHERE a.grantee = 0 AND a.privilege_type = 'EXECUTE')) AS public_execute, COALESCE((SELECT e.extname::text FROM pg_depend d JOIN pg_extension e ON e.oid = d.refobjid WHERE d.classid = 'pg_proc'::regclass AND d.objid = p.oid AND d.refclassid = 'pg_extension'::regclass AND d.deptype = 'e'), '') AS extension FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace WHERE p.prosecdef AND NOT EXISTS (SELECT 1 FROM unnest(p.proconfig) c WHERE c LIKE 'search_path=%') AND n.nspname NOT IN ('pg_catalog', 'information_schema') ORDER BY function_name",
        None,
    )
}
impl HuntDefinerFunctionsStmt {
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
    ) -> HuntDefinerFunctionsQuery<'c, 'a, 's, C, HuntDefinerFunctions, 0> {
        HuntDefinerFunctionsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntDefinerFunctionsBorrowed, tokio_postgres::Error> {
                Ok(HuntDefinerFunctionsBorrowed {
                    function_name: row.try_get(0)?,
                    owner: row.try_get(1)?,
                    owner_superuser: row.try_get(2)?,
                    public_execute: row.try_get(3)?,
                    extension: row.try_get(4)?,
                })
            },
            mapper: |it| HuntDefinerFunctions::from(it),
        }
    }
}
pub struct HuntPublicCreateStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_public_create() -> HuntPublicCreateStmt {
    HuntPublicCreateStmt(
        "SELECT n.nspname::text AS schema_name, pg_get_userbyid(n.nspowner)::text AS owner FROM pg_namespace n WHERE EXISTS (SELECT 1 FROM aclexplode(n.nspacl) a WHERE a.grantee = 0 AND a.privilege_type = 'CREATE') ORDER BY schema_name",
        None,
    )
}
impl HuntPublicCreateStmt {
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
    ) -> HuntPublicCreateQuery<'c, 'a, 's, C, HuntPublicCreate, 0> {
        HuntPublicCreateQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntPublicCreateBorrowed, tokio_postgres::Error> {
                Ok(HuntPublicCreateBorrowed {
                    schema_name: row.try_get(0)?,
                    owner: row.try_get(1)?,
                })
            },
            mapper: |it| HuntPublicCreate::from(it),
        }
    }
}
pub struct HuntPrivilegedLoginsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_privileged_logins() -> HuntPrivilegedLoginsStmt {
    HuntPrivilegedLoginsStmt(
        "SELECT r.rolname::text AS role_name, r.rolsuper AS superuser, r.rolbypassrls AS bypass_rls, r.rolname = current_user AS is_current FROM pg_roles r WHERE r.rolcanlogin AND (r.rolsuper OR r.rolbypassrls) AND r.oid <> 10 ORDER BY role_name",
        None,
    )
}
impl HuntPrivilegedLoginsStmt {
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
    ) -> HuntPrivilegedLoginsQuery<'c, 'a, 's, C, HuntPrivilegedLogins, 0> {
        HuntPrivilegedLoginsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntPrivilegedLoginsBorrowed, tokio_postgres::Error> {
                Ok(HuntPrivilegedLoginsBorrowed {
                    role_name: row.try_get(0)?,
                    superuser: row.try_get(1)?,
                    bypass_rls: row.try_get(2)?,
                    is_current: row.try_get(3)?,
                })
            },
            mapper: |it| HuntPrivilegedLogins::from(it),
        }
    }
}
pub struct HuntPublicGrantsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_public_grants() -> HuntPublicGrantsStmt {
    HuntPublicGrantsStmt(
        "WITH g AS ( SELECT n.nspname::text AS schema_name, c.relname::text AS object_name, a.privilege_type::text AS privilege FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace CROSS JOIN LATERAL aclexplode(c.relacl) a WHERE a.grantee = 0 AND c.relkind IN ('r', 'p', 'v', 'm', 'f', 'S') AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_toast' AND NOT EXISTS (SELECT 1 FROM pg_depend d WHERE d.classid = 'pg_class'::regclass AND d.objid = c.oid AND d.deptype = 'e') ), counted AS ( SELECT schema_name, privilege, count(*) AS objects FROM g GROUP BY schema_name, privilege ) SELECT g.schema_name, bool_or(g.privilege NOT IN ('SELECT', 'REFERENCES')) AS writes, (SELECT string_agg(k.privilege || '=' || k.objects, ', ' ORDER BY k.privilege) FROM counted k WHERE k.schema_name = g.schema_name) AS by_privilege, count(DISTINCT g.object_name)::bigint AS objects, string_agg(DISTINCT g.object_name, ', ' ORDER BY g.object_name) AS object_names, EXISTS (SELECT 1 FROM pg_namespace n CROSS JOIN LATERAL aclexplode(n.nspacl) a WHERE n.nspname = g.schema_name AND a.grantee = 0 AND a.privilege_type = 'USAGE') AS public_schema_usage FROM g GROUP BY g.schema_name ORDER BY g.schema_name",
        None,
    )
}
impl HuntPublicGrantsStmt {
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
    ) -> HuntPublicGrantsQuery<'c, 'a, 's, C, HuntPublicGrants, 0> {
        HuntPublicGrantsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntPublicGrantsBorrowed, tokio_postgres::Error> {
                Ok(HuntPublicGrantsBorrowed {
                    schema_name: row.try_get(0)?,
                    writes: row.try_get(1)?,
                    by_privilege: row.try_get(2)?,
                    objects: row.try_get(3)?,
                    object_names: row.try_get(4)?,
                    public_schema_usage: row.try_get(5)?,
                })
            },
            mapper: |it| HuntPublicGrants::from(it),
        }
    }
}
pub struct HuntCheckpointsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_checkpoints() -> HuntCheckpointsStmt {
    HuntCheckpointsStmt(
        "SELECT num_timed::bigint AS timed, num_requested::bigint AS requested, COALESCE(stats_reset::text, '') AS since, current_setting('max_wal_size') AS max_wal_size, current_setting('checkpoint_timeout') AS checkpoint_timeout FROM pg_stat_checkpointer",
        None,
    )
}
impl HuntCheckpointsStmt {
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
    ) -> HuntCheckpointsQuery<'c, 'a, 's, C, HuntCheckpoints, 0> {
        HuntCheckpointsQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<HuntCheckpointsBorrowed, tokio_postgres::Error> {
                Ok(HuntCheckpointsBorrowed {
                    timed: row.try_get(0)?,
                    requested: row.try_get(1)?,
                    since: row.try_get(2)?,
                    max_wal_size: row.try_get(3)?,
                    checkpoint_timeout: row.try_get(4)?,
                })
            },
            mapper: |it| HuntCheckpoints::from(it),
        }
    }
}
pub struct HuntTempFilesStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_temp_files() -> HuntTempFilesStmt {
    HuntTempFilesStmt(
        "SELECT datname::text AS database_name, temp_files::bigint AS temp_files, temp_bytes::bigint AS temp_bytes, stats_reset IS NOT NULL AS window_known, COALESCE(extract(epoch FROM now() - stats_reset), 0)::float8 AS window_seconds, COALESCE(stats_reset::text, '') AS since, current_setting('work_mem') AS work_mem, current_setting('log_temp_files') AS log_temp_files FROM pg_stat_database WHERE datname IS NOT NULL AND temp_bytes > 0 ORDER BY temp_bytes DESC",
        None,
    )
}
impl HuntTempFilesStmt {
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
    ) -> HuntTempFilesQuery<'c, 'a, 's, C, HuntTempFiles, 0> {
        HuntTempFilesQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntTempFilesBorrowed, tokio_postgres::Error> {
                    Ok(HuntTempFilesBorrowed {
                        database_name: row.try_get(0)?,
                        temp_files: row.try_get(1)?,
                        temp_bytes: row.try_get(2)?,
                        window_known: row.try_get(3)?,
                        window_seconds: row.try_get(4)?,
                        since: row.try_get(5)?,
                        work_mem: row.try_get(6)?,
                        log_temp_files: row.try_get(7)?,
                    })
                },
            mapper: |it| HuntTempFiles::from(it),
        }
    }
}
pub struct HuntMemoryStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn hunt_memory() -> HuntMemoryStmt {
    HuntMemoryStmt(
        "SELECT pg_size_bytes(current_setting('work_mem')) AS work_mem_bytes, current_setting('work_mem') AS work_mem, current_setting('hash_mem_multiplier')::float8 AS hash_mem_multiplier, current_setting('max_connections')::bigint AS max_connections, pg_size_bytes(current_setting('shared_buffers')) AS shared_buffers_bytes, current_setting('shared_buffers') AS shared_buffers",
        None,
    )
}
impl HuntMemoryStmt {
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
    ) -> HuntMemoryQuery<'c, 'a, 's, C, HuntMemory, 0> {
        HuntMemoryQuery {
            client,
            params: [],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<HuntMemoryBorrowed, tokio_postgres::Error> {
                    Ok(HuntMemoryBorrowed {
                        work_mem_bytes: row.try_get(0)?,
                        work_mem: row.try_get(1)?,
                        hash_mem_multiplier: row.try_get(2)?,
                        max_connections: row.try_get(3)?,
                        shared_buffers_bytes: row.try_get(4)?,
                        shared_buffers: row.try_get(5)?,
                    })
                },
            mapper: |it| HuntMemory::from(it),
        }
    }
}
