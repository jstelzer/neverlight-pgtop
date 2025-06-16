pub const LONG_RUNNING_TRANSACTIONS: &str = r#"
    SELECT datname, pid, usename, state, backend_xmin, xact_start
    FROM pg_stat_activity
    WHERE backend_xmin IS NOT NULL
    ORDER BY age(backend_xmin) DESC
"#;

pub const LOCK_INFO: &str = r#"
    SELECT
        S.pid,
        age(clock_timestamp(), query_start)::text AS age,
        usename,
        query,
        L.mode,
        L.locktype,
        L.granted
    FROM pg_stat_activity S
    INNER JOIN pg_locks L ON S.pid = L.pid
    ORDER BY L.granted, L.pid DESC
"#;

pub const TABLE_BLOAT: &str = r#"
    WITH foo AS (
        SELECT
            schemaname,
            tablename,
            hdr,
            ma,
            bs,
            SUM((1-null_frac)*avg_width) AS datawidth,
            MAX(null_frac) AS maxfracsum,
            hdr + (
                SELECT 1 + COUNT(*)/8
                FROM pg_stats s2
                WHERE null_frac <> 0
                  AND s2.schemaname = s.schemaname
                  AND s2.tablename = s.tablename
            ) AS nullhdr
        FROM pg_stats s,
            (
                SELECT
                    (SELECT current_setting('block_size')::NUMERIC) AS bs,
                    CASE WHEN SUBSTRING(v,12,3) IN ('8.0','8.1','8.2') THEN 27 ELSE 23 END AS hdr,
                    CASE WHEN v ~ 'mingw32' THEN 8 ELSE 4 END AS ma
                FROM (SELECT version() AS v) AS foo
            ) AS constants
        GROUP BY 1,2,3,4,5
    ),
    rs AS (
        SELECT
            ma,
            bs,
            schemaname,
            tablename,
            (datawidth + (hdr + ma - (CASE WHEN hdr%ma=0 THEN ma ELSE hdr%ma END)))::NUMERIC AS datahdr,
            (maxfracsum * (nullhdr + ma - (CASE WHEN nullhdr%ma=0 THEN ma ELSE nullhdr%ma END))) AS nullhdr2
        FROM foo
    ),
    sml AS (
        SELECT
            schemaname,
            tablename,
            cc.reltuples,
            cc.relpages,
            bs,
            CEIL((cc.reltuples * ((datahdr + ma - (CASE WHEN datahdr%ma=0 THEN ma ELSE datahdr%ma END)) + nullhdr2 + 4)) / (bs-20::FLOAT)) AS otta,
            COALESCE(c2.relname,'?') AS iname,
            COALESCE(c2.reltuples,0) AS ituples,
            COALESCE(c2.relpages,0) AS ipages,
            COALESCE(CEIL((c2.reltuples * (datahdr-12)) / (bs-20::FLOAT)),0) AS iotta
        FROM rs
        JOIN pg_class cc ON cc.relname = rs.tablename
        JOIN pg_namespace nn ON cc.relnamespace = nn.oid
            AND nn.nspname = rs.schemaname
            AND nn.nspname <> 'information_schema'
        LEFT JOIN pg_index i ON indrelid = cc.oid
        LEFT JOIN pg_class c2 ON c2.oid = i.indexrelid
    )
    SELECT
        current_database() as current_database,
        schemaname,
        tablename,
        ROUND((CASE WHEN otta=0 THEN 0.0 ELSE sml.relpages::FLOAT/otta END)::NUMERIC,1)::text AS tbloat,
        (CASE WHEN relpages < otta THEN 0 ELSE bs*(sml.relpages-otta)::BIGINT END)::text AS wastedbytes,
        iname,
        ROUND((CASE WHEN iotta=0 OR ipages=0 THEN 0.0 ELSE ipages::FLOAT/iotta END)::NUMERIC,1)::text AS ibloat,
        (CASE WHEN ipages < iotta THEN 0 ELSE bs*(ipages-iotta) END) AS wastedibytes
    FROM sml
    ORDER BY wastedbytes DESC
"#;

pub const ACTIVE_CONNECTIONS: &str = r#"
    SELECT datname, usename, client_addr::text, application_name, state, query_start, query
    FROM pg_stat_activity
    ORDER BY query_start DESC
"#;

pub const DATABASE_SIZES: &str = r#"
    SELECT datname, pg_size_pretty(pg_database_size(datname)) AS size
    FROM pg_database
    ORDER BY pg_database_size(datname) DESC
"#;

// Sessions idle in transaction (potentially holding locks)
pub const IDLE_IN_TRANSACTION: &str = r#"
    SELECT datname, pid, usename, application_name, client_addr::text, state, xact_start, query
    FROM pg_stat_activity
    WHERE state = 'idle in transaction'
    ORDER BY xact_start DESC
"#;

// Slowest currently running queries (by time spent)
pub const SLOW_QUERIES: &str = r#"
    SELECT pid, usename, datname, state, query_start, now() - query_start AS duration, query
    FROM pg_stat_activity
    WHERE state = 'active'
    ORDER BY duration DESC
    LIMIT 10
"#;

// Tables with highest sequential scans (I/O heavy)
pub const HIGH_IO_TABLES: &str = r#"
    SELECT relname AS table, seq_scan, idx_scan, n_tup_ins, n_tup_upd, n_tup_del
    FROM pg_stat_user_tables
    ORDER BY seq_scan DESC
    LIMIT 10
"#;

// Queries causing temp file usage
pub const TEMP_FILE_USAGE: &str = r#"
    SELECT datname, pid, usename, query, temp_files, temp_bytes
    FROM pg_stat_activity
    JOIN pg_stat_database ON pg_stat_activity.datid = pg_stat_database.datid
    WHERE temp_files > 0 OR temp_bytes > 0
    ORDER BY temp_bytes DESC
    LIMIT 10
"#;

// Autovacuum stats
pub const AUTOVACUUM_STATS: &str = r#"
    SELECT relname, last_autovacuum, last_autoanalyze, n_live_tup, n_dead_tup
    FROM pg_stat_user_tables
    ORDER BY last_autovacuum DESC NULLS LAST
    LIMIT 20
"#;

// Config check (SHOW ALL)
pub const CONFIG_CHECK: &str = r#"SHOW ALL;"#;

// Background writer stats
pub const BG_WRITER_STATS: &str = r#"
    SELECT * FROM pg_stat_bgwriter;
"#;

// Checkpoints, WAL stats
pub const CHECKPOINT_STATS: &str = r#"
    SELECT checkpoints_timed, checkpoints_req, checkpoint_write_time, checkpoint_sync_time, buffers_checkpoint, buffers_clean, maxwritten_clean, buffers_backend, buffers_alloc
    FROM pg_stat_bgwriter;
"#;

// Index bloat (estimation)
pub const INDEX_BLOAT: &str = r#"
    SELECT
        nspname AS schema_name,
        relname AS index_name,
        pg_size_pretty(pg_relation_size(i.indexrelid)) AS index_size,
        idx_scan,
        idx_tup_read,
        idx_tup_fetch
    FROM pg_stat_user_indexes ui
    JOIN pg_index i ON ui.indexrelid = i.indexrelid
    JOIN pg_class c ON c.oid = ui.indexrelid
    JOIN pg_namespace n ON n.oid = c.relnamespace
    ORDER BY pg_relation_size(i.indexrelid) DESC
    LIMIT 10;
"#;

// TOAST table usage (large objects, out-of-line storage)
pub const TOAST_USAGE: &str = r#"
    SELECT
        c.relname AS table_name,
        t.oid AS toast_table_oid,
        pg_size_pretty(pg_total_relation_size(t.oid)) AS toast_table_size
    FROM pg_class c
    JOIN pg_class t ON c.reltoastrelid = t.oid
    WHERE c.relkind = 'r'
      AND c.reltoastrelid != 0
    ORDER BY pg_total_relation_size(t.oid) DESC
    LIMIT 10;
"#;
