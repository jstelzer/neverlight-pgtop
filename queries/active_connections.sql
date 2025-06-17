--! active_connections
SELECT datname::text, usename::text, client_addr, application_name, state, query_start, query
FROM pg_stat_activity
ORDER BY query_start DESC;
