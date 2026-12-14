--! database_sizes
SELECT datname::text, pg_database_size(datname) AS size_bytes
FROM pg_database
ORDER BY size_bytes DESC;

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
  a.backend_start::text      AS backend_start,
  EXTRACT(EPOCH FROM (now() - a.backend_start))::bigint as backend_age
FROM pg_stat_progress_vacuum AS p
JOIN pg_stat_activity       AS a ON a.pid = p.pid
JOIN pg_class               AS c ON c.oid = p.relid
JOIN pg_namespace           AS n ON n.oid = c.relnamespace
WHERE a.backend_type LIKE 'autovacuum%'
ORDER BY a.datname::text, n.nspname::text, c.relname::text;

--! checkpoint_stats
-- Checkpoints since the last reset (pg_stat_checkpointer). Requested ones
-- come from WAL filling max_wal_size, not checkpoint_timeout: a high share
-- means max_wal_size is too small for the write load, and every checkpoint
-- comes sooner and heavier than planned. Restartpoints are a standby's
-- checkpoints.
SELECT
    num_timed AS timed,
    num_requested AS requested,
    COALESCE(round(100.0 * num_requested / NULLIF(num_timed + num_requested, 0), 1), 0)::float8
        AS requested_pct,
    round(write_time)::bigint AS write_ms,
    round(sync_time)::bigint AS sync_ms,
    COALESCE(round((write_time + sync_time) / NULLIF(num_timed + num_requested, 0)), 0)::bigint
        AS avg_ms_per_checkpoint,
    buffers_written,
    restartpoints_timed + restartpoints_req AS restartpoints,
    COALESCE((now() - stats_reset)::text, 'never') AS since_reset
FROM pg_stat_checkpointer;

--! io_stats
-- Who does the server's I/O (pg_stat_io), busiest first: reads that missed
-- shared buffers, writes, extends, fsyncs, by backend type, object and
-- context. Client backends writing or fsyncing themselves means the
-- background writer and checkpointer aren't keeping up. Times are 0 unless
-- track_io_timing is on.
SELECT
    backend_type,
    object,
    context,
    COALESCE(reads, 0) AS reads,
    COALESCE(round(read_time), 0)::bigint AS read_ms,
    COALESCE(writes, 0) AS writes,
    COALESCE(round(write_time), 0)::bigint AS write_ms,
    COALESCE(extends, 0) AS extends,
    COALESCE(hits, 0) AS hits,
    COALESCE(round(100.0 * hits / NULLIF(hits + reads, 0), 1), 0)::float8 AS hit_pct,
    COALESCE(evictions, 0) AS evictions,
    COALESCE(fsyncs, 0) AS fsyncs
FROM pg_stat_io
WHERE COALESCE(reads, 0) + COALESCE(writes, 0) + COALESCE(extends, 0) + COALESCE(fsyncs, 0) > 0
ORDER BY COALESCE(reads, 0) + COALESCE(writes, 0) + COALESCE(extends, 0) DESC,
         backend_type, object, context
LIMIT 30;

--! index_bloat
SELECT
    relname::text AS index_name,
    pg_relation_size(oid) AS index_size_bytes
FROM
    pg_class
WHERE
    relkind = 'i'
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
  COALESCE(s.last_autovacuum::text, 'never')  AS last_autovacuum,
  COALESCE(s.last_vacuum::text, 'never')      AS last_vacuum,
  COALESCE(s.last_analyze::text, 'never')     AS last_analyze,
  COALESCE(s.last_autoanalyze::text, 'never') AS last_autoanalyze
FROM toast t
LEFT JOIN tstats s USING (toast_oid)
ORDER BY toast_total_bytes DESC NULLS LAST, t.schema_name, t.table_name;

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

--! config_check
SELECT
  name::text AS name,
  COALESCE(setting, '') AS current_value,
  COALESCE(unit, '') AS unit,
  COALESCE(source, '') AS source,
  pending_restart,
  COALESCE(
  CASE
    WHEN name IN ('shared_buffers','work_mem','maintenance_work_mem','effective_cache_size') THEN 'Memory'
    WHEN name IN ('wal_level','archive_mode','archive_command') THEN 'WAL'
    WHEN name IN ('checkpoint_timeout','checkpoint_completion_target') THEN 'Checkpoint'
    WHEN name IN ('autovacuum','autovacuum_vacuum_cost_delay','autovacuum_vacuum_scale_factor','autovacuum_analyze_scale_factor','autovacuum_naptime') THEN 'Autovacuum'
    WHEN name IN ('max_connections','superuser_reserved_connections','max_worker_processes','max_parallel_workers','max_parallel_workers_per_gather') THEN 'Connections'
    WHEN name IN ('shared_preload_libraries','track_io_timing','pg_stat_statements.track') THEN 'Extensions/Stats'
    WHEN name IN ('random_page_cost','seq_page_cost','effective_cache_size') THEN 'Planner'
    WHEN name IN ('log_min_duration_statement','log_checkpoints','log_autovacuum_min_duration') THEN 'Logging'
    ELSE 'Other'
  END::text, '') AS section,
  COALESCE(
  CASE
    WHEN name = 'autovacuum' AND setting = 'off' THEN 'Autovacuum disabled'
    WHEN name = 'statement_timeout' AND setting = '0' THEN 'No statement timeout'
    WHEN name = 'idle_in_transaction_session_timeout' AND setting = '0' THEN 'No idle-in-tx timeout'
    WHEN name = 'checkpoint_completion_target' AND (setting)::float < 0.5 THEN 'Low checkpoint completion target'
    WHEN name = 'synchronous_commit' AND setting = 'off' THEN 'Sync commit off (risk of data loss)'
    WHEN name = 'track_io_timing' AND setting = 'off' THEN 'track_io_timing off (reduced observability)'
    ELSE NULL
  END::text, '') AS note,
  COALESCE(
  CASE
    WHEN name = 'autovacuum' AND setting = 'off' THEN 'error'
    WHEN name IN ('statement_timeout','idle_in_transaction_session_timeout') AND setting = '0' THEN 'warn'
    WHEN name = 'synchronous_commit' AND setting = 'off' THEN 'warn'
    WHEN name = 'checkpoint_completion_target' AND (setting)::float < 0.5 THEN 'info'
    WHEN pending_restart THEN 'info'
    ELSE NULL
  END::text, '') AS severity
FROM pg_settings
ORDER BY section, name;

--! schema_by_size
 SELECT
  n.nspname::text AS schema_name,
  pg_size_pretty(SUM(pg_total_relation_size(c.oid))::bigint) AS total_size,
  SUM(pg_total_relation_size(c.oid))::bigint AS total_size_bytes 
FROM pg_namespace AS n
JOIN pg_class AS c ON c.relnamespace = n.oid
WHERE n.nspname NOT IN ('pg_catalog', 'information_schema')
  AND n.nspname NOT LIKE 'pg_toast%'
  AND c.relkind IN ('r','m','p','t','f')
GROUP BY n.nspname
ORDER BY total_size_bytes DESC;
