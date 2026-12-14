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

--! idle_in_transaction
SELECT COALESCE(datname::text, '') AS datname, pid, COALESCE(usename::text, '') AS usename, COALESCE(application_name::text, '') AS application_name, COALESCE(client_addr::text, '') AS client_addr, COALESCE(state::text, '') AS state, COALESCE(xact_start::text, '') AS xact_start, COALESCE(query::text, '') AS query
FROM pg_stat_activity
WHERE state = 'idle in transaction'
ORDER BY xact_start DESC;

--! long_running_transactions
SELECT COALESCE(datname::text, '') AS datname, pid, COALESCE(usename::text, '') AS usename, COALESCE(state::text, '') AS state, backend_xmin::text, COALESCE(xact_start::text, '') AS xact_start
FROM pg_stat_activity
WHERE backend_xmin IS NOT NULL
ORDER BY age(backend_xmin) DESC;

--! slow_queries
SELECT pid, COALESCE(usename::text, '') AS usename, COALESCE(datname::text, '') AS datname, COALESCE(state::text, '') AS state, COALESCE(query_start::text, '') AS query_start, COALESCE((now() - query_start)::text, '') AS duration, COALESCE(query::text, '') AS query
FROM pg_stat_activity
WHERE state = 'active'
ORDER BY now() - query_start DESC NULLS LAST
LIMIT 10;

--! high_io_tables
SELECT relname::text AS table, COALESCE(seq_scan, 0) AS seq_scan, COALESCE(idx_scan, 0) AS idx_scan, COALESCE(n_tup_ins, 0) AS n_tup_ins, COALESCE(n_tup_upd, 0) AS n_tup_upd, COALESCE(n_tup_del, 0) AS n_tup_del
FROM pg_stat_user_tables
ORDER BY seq_scan DESC
LIMIT 10;

--! temp_file_usage
-- Temp files per database since its stats were reset: sorts, hashes and
-- materializations that didn't fit in work_mem and spilled to disk. Both
-- are counters: `r` shows the spill per second.
SELECT
  datname::text AS datname,
  temp_files,
  temp_bytes,
  COALESCE(stats_reset::text, 'never') AS stats_reset
FROM pg_stat_database
WHERE datname IS NOT NULL
ORDER BY temp_bytes DESC, datname;
