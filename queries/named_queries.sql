--! high_io_tables
SELECT relname::text AS table, seq_scan, idx_scan, n_tup_ins, n_tup_upd, n_tup_del
FROM pg_stat_user_tables
ORDER BY seq_scan DESC
LIMIT 10;

--! idle_in_transaction
SELECT datname::text, pid, usename::text, application_name::text, client_addr::text, state::text, xact_start::text, query::text
FROM pg_stat_activity
WHERE state = 'idle in transaction'
ORDER BY xact_start DESC;

--! lock_info
SELECT
    S.pid,
    age(clock_timestamp(), query_start)::text AS age,
    usename::text,
    query::text,
    L.mode,
    L.locktype,
    L.granted
FROM pg_stat_activity S
INNER JOIN pg_locks L ON S.pid = L.pid
ORDER BY L.granted, L.pid DESC;

--! long_running_transactions
SELECT datname::text, pid, usename::text, state::text, backend_xmin::text, xact_start::text
FROM pg_stat_activity
WHERE backend_xmin IS NOT NULL
ORDER BY age(backend_xmin) DESC;

--! slow_queries
SELECT pid, usename::text, datname::text, state::text, query_start::text, (now() - query_start)::text AS duration, query::text
FROM pg_stat_activity
WHERE state = 'active'
ORDER BY duration DESC
LIMIT 10;

--! temp_file_usage
SELECT pg_stat_database.datname::text, pid, usename::text, query::text, temp_files, temp_bytes
FROM pg_stat_activity
JOIN pg_stat_database ON pg_stat_activity.datid = pg_stat_database.datid
WHERE temp_files > 0 OR temp_bytes > 0
ORDER BY temp_bytes DESC
LIMIT 10;

--! active_connections
SELECT
  COALESCE(datname::text, '') AS datname,
  COALESCE(usename::text, '') AS usename,
  COALESCE(client_addr::text, '') AS client_addr,
  COALESCE(application_name::text, '') AS application_name,
  COALESCE(state::text, '')           AS state,
  COALESCE(query_start::text, '')     AS query_start,
  COALESCE(query::text, '')           AS query
FROM pg_stat_activity
ORDER BY query_start DESC NULLS LAST;

--! database_sizes
SELECT datname::text, pg_database_size(datname) AS size_bytes
FROM pg_database
ORDER BY size_bytes DESC;

--! table_bloat
-- Approximation placeholder: shows user tables with zeroed bloat metrics.
-- Replace with a more accurate query if pgstattuple is available.
SELECT
    nsp.nspname::text AS schema,
    c.relname::text   AS table,
    0::bigint         AS live_bytes,
    0::bigint         AS dead_bytes,
    0::double precision AS bloat_ratio
FROM pg_class c
JOIN pg_namespace nsp ON nsp.oid = c.relnamespace
WHERE c.relkind = 'r'
ORDER BY nsp.nspname, c.relname;

--! auto_vacuum_stats
SELECT
  a.datname::text            AS database_name,  
  n.nspname::text            AS schema_name,     
  c.relname::text            AS table_name,      
  p.pid,
  p.phase,
  p.heap_blks_total,
  p.heap_blks_scanned,
  p.heap_blks_vacuumed,
  p.index_vacuum_count,
  p.num_dead_item_ids        AS dead_item_ids,   
  a.backend_start,
  EXTRACT(EPOCH FROM (now() - a.backend_start))::bigint as backend_age
FROM pg_stat_progress_vacuum AS p
JOIN pg_stat_activity       AS a ON a.pid = p.pid
JOIN pg_class               AS c ON c.oid = p.relid
JOIN pg_namespace           AS n ON n.oid = c.relnamespace
WHERE a.backend_type LIKE 'autovacuum%'
ORDER BY a.datname::text, n.nspname::text, c.relname::text;

--! checkpoint_stats_pg17
SELECT
  num_timed                       AS checkpoints_timed,
  num_requested                   AS checkpoints_requested,
  write_time                      AS checkpoint_write_time_ms,
  sync_time                       AS checkpoint_sync_time_ms,
  buffers_written                 AS buffers_checkpoint,
  EXTRACT(EPOCH FROM stats_reset)::bigint AS stats_reset_epoch
FROM pg_stat_checkpointer;


--  CREATE EXTENSION pgstattuple
--! index_bloat
SELECT
    relname::text AS index_name,
    pg_relation_size(oid) AS index_size_bytes
FROM
    pg_class
WHERE
    relkind = 'i' -- 'i' for index
ORDER BY
    index_size_bytes DESC;

--! toast_stats
WITH base AS (
  SELECT
    n.nspname::text AS schema_name,
    c.relname::text AS table_name,
    c.oid           AS table_oid,
    c.reltoastrelid AS toast_oid
  FROM pg_class c
  JOIN pg_namespace n ON n.oid = c.relnamespace
  WHERE c.relkind = 'r'
    AND n.nspname NOT IN ('pg_catalog','information_schema','pg_toast')
    AND c.reltoastrelid <> 0
),
toast AS (
  SELECT
    b.schema_name,
    b.table_name,
    b.table_oid,
    b.toast_oid,
    tn.nspname::text  AS toast_schema,
    tc.relname::text  AS toast_table_name,
    pg_relation_size(b.toast_oid) AS toast_table_bytes,
    pg_indexes_size(b.toast_oid)  AS toast_index_bytes
  FROM base b
  JOIN pg_class tc      ON tc.oid = b.toast_oid
  JOIN pg_namespace tn  ON tn.oid = tc.relnamespace
),
tstats AS (
  SELECT
    relid            AS toast_oid,
    n_live_tup,
    n_dead_tup,
    last_autovacuum,
    last_vacuum,
    last_analyze,
    last_autoanalyze
  FROM pg_stat_all_tables
)
SELECT
  t.schema_name,
  t.table_name,
  t.toast_schema,
  t.toast_table_name,
  (t.toast_table_bytes + t.toast_index_bytes)::bigint AS toast_total_bytes,
  t.toast_table_bytes::bigint                         AS toast_table_bytes,
  t.toast_index_bytes::bigint                         AS toast_index_bytes,
  s.n_live_tup::bigint                                AS toast_live_tuples,
  s.n_dead_tup::bigint                                AS toast_dead_tuples,
  s.last_autovacuum,
  s.last_vacuum,
  s.last_analyze,
  s.last_autoanalyze
FROM toast t
LEFT JOIN tstats s USING (toast_oid)
ORDER BY toast_total_bytes DESC NULLS LAST, t.schema_name, t.table_name;
