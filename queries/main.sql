--! lock_info
SELECT
    S.pid,
    COALESCE(age(clock_timestamp(), query_start)::text, '') AS age,
    COALESCE(usename::text, '') AS usename,
    COALESCE(query::text, '') AS query,
    L.mode,
    L.locktype,
    L.granted
FROM pg_stat_activity S
INNER JOIN pg_locks L ON S.pid = L.pid
ORDER BY L.granted, L.pid DESC;
