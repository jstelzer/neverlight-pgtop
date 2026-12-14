--! blocking_chains
-- Who waits on whom, as the lock manager sees it (pg_blocking_pids): that
-- includes the queue behind a waiting ACCESS EXCLUSIVE, where later readers
-- wait on the DDL, not on the reader the DDL waits for. Only backends
-- waiting on a lock are asked, which keeps it cheap.
SELECT
    w.pid AS waiting_pid,
    COALESCE(w.usename::text, '') AS waiting_user,
    COALESCE(w.datname::text, '') AS waiting_db,
    COALESCE(wl.mode, '') AS waiting_mode,
    COALESCE((now() - w.query_start)::text, '') AS waiting_for,
    b.pid AS blocking_pid,
    COALESCE(b.usename::text, '') AS blocking_user,
    COALESCE(b.state, '') AS blocking_state,
    COALESCE(w.query::text, '') AS waiting_query,
    COALESCE(b.query::text, '') AS blocking_query
FROM pg_stat_activity w
CROSS JOIN LATERAL unnest(pg_blocking_pids(w.pid)) AS blocker(pid)
JOIN pg_stat_activity b ON b.pid = blocker.pid
LEFT JOIN LATERAL (
    SELECT l.mode FROM pg_locks l WHERE l.pid = w.pid AND NOT l.granted LIMIT 1
) wl ON true
WHERE w.wait_event_type = 'Lock'
ORDER BY w.pid, b.pid;
