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
-- Estimated bloat per table: the heap pages a table has (relpages) against
-- the pages its rows would fill at their average width and the table's
-- fillfactor, from planner statistics (pg_stats). Approximate and cheap: no
-- table is read, and it's as current as the last ANALYZE. pg_stats shows
-- only columns this role may SELECT, so a table it can't read, or one never
-- analyzed, isn't estimated: the last row counts those.
WITH tables AS (
  SELECT
    n.nspname::text AS schema,
    c.relname::text AS table_name,
    c.relpages::bigint AS pages,
    c.reltuples::float8 AS tuples,
    COALESCE((SELECT substring(o FROM 'fillfactor=([0-9]+)')::int
              FROM unnest(c.reloptions) AS o WHERE o LIKE 'fillfactor=%'), 100) AS fillfactor,
    count(*) AS columns,
    count(s.attname) AS columns_with_stats,
    COALESCE(sum((1 - s.null_frac) * s.avg_width), 0)::float8 AS data_width,
    COALESCE(bool_or(s.null_frac > 0), false) AS has_nulls
  FROM pg_class c
  JOIN pg_namespace n ON n.oid = c.relnamespace
  JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped
  LEFT JOIN pg_stats s ON s.schemaname = n.nspname AND s.tablename = c.relname
    AND s.attname = a.attname AND NOT s.inherited
  WHERE c.relkind IN ('r', 'm')
    AND n.nspname NOT IN ('pg_catalog', 'information_schema')
    AND n.nspname NOT LIKE 'pg_toast%'
  GROUP BY n.nspname, c.relname, c.relpages, c.reltuples, c.reloptions
),
estimated AS (
  -- Rows a page holds: the page less its 24-byte header, filled to
  -- fillfactor, over a row's size: its 4-byte line pointer, the 23-byte
  -- tuple header and null bitmap padded to 8, then its data padded to 8.
  SELECT schema, table_name, pages, tuples,
    GREATEST(floor(
      (current_setting('block_size')::int - 24) * fillfactor / 100.0
      / (4 + ceil((23 + CASE WHEN has_nulls THEN (columns + 7) / 8 ELSE 0 END) / 8.0) * 8
           + ceil(data_width / 8.0) * 8)
    ), 1)::float8 AS rows_per_page
  FROM tables
  WHERE columns = columns_with_stats AND tuples >= 0
),
excess AS (
  SELECT schema, table_name, pages,
    GREATEST(pages - ceil(tuples / rows_per_page)::bigint, 0) AS extra_pages
  FROM estimated
)
SELECT schema, "table", table_bytes, bloat_bytes, bloat_pct FROM (
  SELECT 0 AS ord, schema, table_name AS "table",
    pages * current_setting('block_size')::bigint AS table_bytes,
    extra_pages * current_setting('block_size')::bigint AS bloat_bytes,
    CASE WHEN pages > 0 THEN round(100.0 * extra_pages / pages, 1) ELSE 0 END::float8 AS bloat_pct
  FROM excess
  UNION ALL
  SELECT 1, '',
    format('%s tables not estimated: no statistics this role can read (never analyzed, or needs SELECT on them or pg_read_all_data)', count(*)),
    0, 0, 0
  FROM tables WHERE columns <> columns_with_stats OR tuples < 0
  HAVING count(*) > 0
) AS rows
ORDER BY ord, bloat_bytes DESC, schema, "table";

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
    -- neverlight-pgtop sets these for its own session at connect: what this session
    -- shows isn't the server's, so nothing is judged from it
    WHEN source = 'client' THEN 'Set by neverlight-pgtop for its own session: not the server''s value'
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
    WHEN source = 'client' THEN NULL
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
