--! slow_queries
SELECT pid, usename::text, datname::text, state::text, query_start::text, (now() - query_start)::text AS duration, query::text
FROM pg_stat_activity
WHERE state = 'active'
ORDER BY duration DESC
LIMIT 10;
