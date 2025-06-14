// @generated automatically by Diesel CLI.

pub mod pg_catalog {
}
// @generated automatically by Diesel CLI.

pub mod pg_catalog {
    pub mod sql_types {
        #[derive(diesel::sql_types::SqlType)]
        #[diesel(postgres_type(name = "anyarray", schema = "pg_catalog"))]
        pub struct Anyarray;

        #[derive(diesel::sql_types::SqlType)]
        #[diesel(postgres_type(name = "int2vector", schema = "pg_catalog"))]
        pub struct Int2vector;

        #[derive(diesel::sql_types::SqlType)]
        #[diesel(postgres_type(name = "name", schema = "pg_catalog"))]
        pub struct Name;

        #[derive(diesel::sql_types::SqlType)]
        #[diesel(postgres_type(name = "pg_dependencies", schema = "pg_catalog"))]
        pub struct PgDependencies;

        #[derive(diesel::sql_types::SqlType)]
        #[diesel(postgres_type(name = "pg_mcv_list", schema = "pg_catalog"))]
        pub struct PgMcvList;

        #[derive(diesel::sql_types::SqlType)]
        #[diesel(postgres_type(name = "pg_ndistinct", schema = "pg_catalog"))]
        pub struct PgNdistinct;

        #[derive(diesel::sql_types::SqlType)]
        #[diesel(postgres_type(name = "pg_node_tree", schema = "pg_catalog"))]
        pub struct PgNodeTree;

        #[derive(diesel::sql_types::SqlType)]
        #[diesel(postgres_type(name = "pg_statistic", schema = "pg_catalog"))]
        pub struct PgStatistic;
    }

    diesel::table! {
        use diesel::sql_types::*;
        use super::sql_types::Anyarray;

        pg_catalog.pg_statistic (starelid, staattnum, stainherit) {
            starelid -> Oid,
            staattnum -> Int2,
            stainherit -> Bool,
            stanullfrac -> Float4,
            stawidth -> Int4,
            stadistinct -> Float4,
            stakind1 -> Int2,
            stakind2 -> Int2,
            stakind3 -> Int2,
            stakind4 -> Int2,
            stakind5 -> Int2,
            staop1 -> Oid,
            staop2 -> Oid,
            staop3 -> Oid,
            staop4 -> Oid,
            staop5 -> Oid,
            stacoll1 -> Oid,
            stacoll2 -> Oid,
            stacoll3 -> Oid,
            stacoll4 -> Oid,
            stacoll5 -> Oid,
            stanumbers1 -> Nullable<Array<Nullable<Float4>>>,
            stanumbers2 -> Nullable<Array<Nullable<Float4>>>,
            stanumbers3 -> Nullable<Array<Nullable<Float4>>>,
            stanumbers4 -> Nullable<Array<Nullable<Float4>>>,
            stanumbers5 -> Nullable<Array<Nullable<Float4>>>,
            stavalues1 -> Nullable<Anyarray>,
            stavalues2 -> Nullable<Anyarray>,
            stavalues3 -> Nullable<Anyarray>,
            stavalues4 -> Nullable<Anyarray>,
            stavalues5 -> Nullable<Anyarray>,
        }
    }

    diesel::table! {
        use diesel::sql_types::*;
        use super::sql_types::Name;
        use super::sql_types::Int2vector;
        use super::sql_types::PgNodeTree;

        pg_catalog.pg_statistic_ext (oid) {
            oid -> Oid,
            stxrelid -> Oid,
            stxname -> Name,
            stxnamespace -> Oid,
            stxowner -> Oid,
            stxstattarget -> Int4,
            stxkeys -> Int2vector,
            stxkind -> Array<Nullable<Char>>,
            stxexprs -> Nullable<PgNodeTree>,
        }
    }

    diesel::table! {
        use diesel::sql_types::*;
        use super::sql_types::PgNdistinct;
        use super::sql_types::PgDependencies;
        use super::sql_types::PgMcvList;
        use super::sql_types::PgStatistic;

        pg_catalog.pg_statistic_ext_data (stxoid, stxdinherit) {
            stxoid -> Oid,
            stxdinherit -> Bool,
            stxdndistinct -> Nullable<PgNdistinct>,
            stxddependencies -> Nullable<PgDependencies>,
            stxdmcv -> Nullable<PgMcvList>,
            stxdexpr -> Nullable<Array<Nullable<PgStatistic>>>,
        }
    }

    diesel::allow_tables_to_appear_in_same_query!(
        pg_statistic,
        pg_statistic_ext,
        pg_statistic_ext_data,
    );
}
