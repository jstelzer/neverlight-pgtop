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
SELECT datname::text, pid, usename::text, application_name::text, client_addr::text, state::text, xact_start::text, query::text
FROM pg_stat_activity
WHERE state = 'idle in transaction'
ORDER BY xact_start DESC;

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

--! high_io_tables
SELECT relname::text AS table, COALESCE(seq_scan, 0) AS seq_scan, COALESCE(idx_scan, 0) AS idx_scan, COALESCE(n_tup_ins, 0) AS n_tup_ins, COALESCE(n_tup_upd, 0) AS n_tup_upd, COALESCE(n_tup_del, 0) AS n_tup_del
FROM pg_stat_user_tables
ORDER BY seq_scan DESC
LIMIT 10;

--! temp_file_usage
SELECT pg_stat_database.datname::text, pid, usename::text, query::text, temp_files, temp_bytes
FROM pg_stat_activity
JOIN pg_stat_database ON pg_stat_activity.datid = pg_stat_database.datid
WHERE temp_files > 0 OR temp_bytes > 0
ORDER BY temp_bytes DESC
LIMIT 10;
