--! long_running_transactions
SELECT datname::text, pid, usename::text, state::text, backend_xmin::text, xact_start::text
FROM pg_stat_activity
WHERE backend_xmin IS NOT NULL
ORDER BY age(backend_xmin) DESC;
