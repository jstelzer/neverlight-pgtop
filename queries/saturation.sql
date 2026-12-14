--! connection_headroom
-- Client backends against what max_connections leaves after the reserved
-- slots, then where they come from: by state, and the top users,
-- applications and client addresses. Running out refuses new connections.
WITH lim AS (
    SELECT current_setting('max_connections')::int
         - current_setting('superuser_reserved_connections')::int
         - current_setting('reserved_connections')::int AS usable
),
c AS (
    SELECT * FROM pg_stat_activity WHERE backend_type = 'client backend'
),
counted AS (
    SELECT 1 AS ord, 'limit' AS kind, 'max_connections - reserved' AS name,
           (SELECT usable FROM lim)::bigint AS connections
    UNION ALL
    SELECT 2, 'headroom', 'free', (SELECT usable FROM lim) - (SELECT count(*) FROM c)
    UNION ALL
    SELECT 3, 'state', COALESCE(state, 'unknown'), count(*) FROM c GROUP BY 3
    UNION ALL
    (SELECT 4, 'user', COALESCE(usename::text, ''), count(*) FROM c
     GROUP BY 3 ORDER BY 4 DESC, 3 LIMIT 5)
    UNION ALL
    (SELECT 5, 'application', COALESCE(NULLIF(application_name, ''), '(none)'), count(*) FROM c
     GROUP BY 3 ORDER BY 4 DESC, 3 LIMIT 5)
    UNION ALL
    (SELECT 6, 'client', COALESCE(host(client_addr), 'local socket'), count(*) FROM c
     GROUP BY 3 ORDER BY 4 DESC, 3 LIMIT 5)
)
SELECT kind, name, connections,
       COALESCE(round(100.0 * connections / NULLIF((SELECT usable FROM lim), 0), 1), 0)::float8
           AS pct_of_limit
FROM counted
ORDER BY ord, connections DESC, name;

--! pg_stat_statements_status
-- Whether pg_stat_statements can be read here: the extension is created in
-- this database, and the library is preloaded. A role that can't see
-- shared_preload_libraries gets "loaded", and the query says otherwise.
SELECT
    EXISTS (SELECT 1 FROM pg_extension WHERE extname = 'pg_stat_statements') AS installed,
    COALESCE((SELECT setting ~ '(^|[\s,"])pg_stat_statements([\s,"]|$)'
              FROM pg_settings WHERE name = 'shared_preload_libraries'), true) AS loaded;

--! pg_stat_statements_top
-- The statements that cost the most since the last reset: the top five by
-- total time, mean time, calls, blocks read from outside shared buffers and
-- temp blocks written, each row saying which lists it tops. Run only after
-- pg_stat_statements_status says the view is there.
WITH s AS (
    SELECT calls, total_exec_time, mean_exec_time, rows, shared_blks_read, temp_blks_written,
           query,
           row_number() OVER (ORDER BY total_exec_time DESC) AS r_total,
           row_number() OVER (ORDER BY mean_exec_time DESC) AS r_mean,
           row_number() OVER (ORDER BY calls DESC) AS r_calls,
           row_number() OVER (ORDER BY shared_blks_read DESC) AS r_read,
           row_number() OVER (ORDER BY temp_blks_written DESC) AS r_temp
    FROM pg_stat_statements
)
SELECT
    concat_ws(' ',
        CASE WHEN r_total <= 5 THEN 'total' END,
        CASE WHEN r_mean <= 5 THEN 'mean' END,
        CASE WHEN r_calls <= 5 THEN 'calls' END,
        CASE WHEN r_read <= 5 AND shared_blks_read > 0 THEN 'read' END,
        CASE WHEN r_temp <= 5 AND temp_blks_written > 0 THEN 'temp' END) AS top_by,
    calls,
    round(total_exec_time::numeric, 1)::float8 AS total_ms,
    round(mean_exec_time::numeric, 2)::float8 AS mean_ms,
    rows,
    shared_blks_read,
    temp_blks_written,
    COALESCE(left(regexp_replace(query, '\s+', ' ', 'g'), 200), '') AS query
FROM s
WHERE r_total <= 5 OR r_mean <= 5 OR r_calls <= 5
   OR (r_read <= 5 AND shared_blks_read > 0)
   OR (r_temp <= 5 AND temp_blks_written > 0)
ORDER BY total_exec_time DESC
LIMIT 25;

--! replication_lag
-- Each standby streaming from this server: how far behind it is in bytes
-- (sent, flushed, replayed) and in time. Bytes are against this server's
-- current WAL position, or the last received one on a cascading standby.
WITH cur AS (
    SELECT CASE WHEN pg_is_in_recovery() THEN pg_last_wal_receive_lsn()
                ELSE pg_current_wal_lsn() END AS lsn
)
SELECT
    COALESCE(NULLIF(r.application_name, ''), '(none)') AS standby,
    COALESCE(host(r.client_addr), 'local socket') AS client,
    COALESCE(r.state, '') AS state,
    COALESCE(r.sync_state, '') AS sync_state,
    COALESCE(pg_wal_lsn_diff(cur.lsn, r.sent_lsn), 0)::bigint AS unsent_bytes,
    COALESCE(pg_wal_lsn_diff(cur.lsn, r.flush_lsn), 0)::bigint AS unflushed_bytes,
    COALESCE(pg_wal_lsn_diff(cur.lsn, r.replay_lsn), 0)::bigint AS unreplayed_bytes,
    COALESCE(r.write_lag::text, '') AS write_lag,
    COALESCE(r.flush_lag::text, '') AS flush_lag,
    COALESCE(r.replay_lag::text, '') AS replay_lag,
    COALESCE((now() - r.reply_time)::text, '') AS since_reply
FROM pg_stat_replication r, cur
ORDER BY unreplayed_bytes DESC
LIMIT 50;

--! wal_archiver
-- Is archive_command keeping up? A failing one keeps every WAL segment it
-- hasn't archived, like a stuck slot: ready_to_archive counts them (-1 when
-- this role may not list the archive status directory).
SELECT
    current_setting('archive_mode') AS archive_mode,
    archived_count,
    failed_count,
    (last_failed_time IS NOT NULL
        AND (last_archived_time IS NULL OR last_failed_time > last_archived_time)) AS failing,
    COALESCE(last_archived_wal, '') AS last_archived_wal,
    COALESCE((now() - last_archived_time)::text, 'never') AS since_archived,
    COALESCE(last_failed_wal, '') AS last_failed_wal,
    COALESCE((now() - last_failed_time)::text, 'never') AS since_failed,
    CASE WHEN has_function_privilege('pg_ls_archive_statusdir()', 'execute')
         THEN (SELECT count(*) FROM pg_ls_archive_statusdir() WHERE name LIKE '%.ready')
         ELSE -1 END::bigint AS ready_to_archive
FROM pg_stat_archiver;

--! database_counters
-- Per database, the counters that mean something went wrong: checksum
-- failures, deadlocks, recovery conflicts, sessions killed or ended by a
-- fatal error, and the share of transactions rolled back. Since the last
-- stats reset.
SELECT
    COALESCE(datname::text, '(shared objects)') AS database,
    COALESCE(checksum_failures, 0) AS checksum_failures,
    deadlocks,
    conflicts,
    sessions_killed,
    sessions_fatal,
    COALESCE(round(100.0 * xact_rollback / NULLIF(xact_commit + xact_rollback, 0), 2), 0)::float8
        AS rollback_pct,
    temp_files,
    pg_size_pretty(temp_bytes) AS temp_size,
    COALESCE((now() - stats_reset)::text, 'never') AS since_reset
FROM pg_stat_database
WHERE datname IS NOT NULL OR COALESCE(checksum_failures, 0) > 0
ORDER BY 2 DESC, deadlocks DESC, conflicts DESC, rollback_pct DESC, database
LIMIT 50;

--! maintenance_progress
-- Every maintenance command running now, from the progress views: VACUUM,
-- ANALYZE, CREATE INDEX / REINDEX, CLUSTER / VACUUM FULL, base backups and
-- COPY. A relation in another database shows by OID: its name can only be
-- looked up there.
WITH p AS (
    SELECT pid, datid, relid, 'VACUUM' AS command, phase,
           heap_blks_scanned::float8 AS done, heap_blks_total::float8 AS total
    FROM pg_stat_progress_vacuum
    UNION ALL
    SELECT pid, datid, relid, 'ANALYZE', phase, sample_blks_scanned, sample_blks_total
    FROM pg_stat_progress_analyze
    UNION ALL
    SELECT pid, datid, relid, command, phase,
           CASE WHEN blocks_total > 0 THEN blocks_done ELSE tuples_done END,
           CASE WHEN blocks_total > 0 THEN blocks_total ELSE tuples_total END
    FROM pg_stat_progress_create_index
    UNION ALL
    SELECT pid, datid, relid, command, phase, heap_blks_scanned, heap_blks_total
    FROM pg_stat_progress_cluster
    UNION ALL
    SELECT pid, NULL::oid, NULL::oid, 'BASE BACKUP', phase, backup_streamed, backup_total
    FROM pg_stat_progress_basebackup
    UNION ALL
    SELECT pid, datid, relid, command, type, bytes_processed, bytes_total
    FROM pg_stat_progress_copy
)
SELECT
    p.pid,
    p.command,
    CASE
        WHEN p.relid IS NULL OR p.relid = 0 THEN ''
        WHEN p.datid = (SELECT oid FROM pg_database WHERE datname = current_database())
            THEN p.relid::regclass::text
        ELSE concat(d.datname, ' oid ', p.relid)
    END AS target,
    COALESCE(p.phase, '') AS phase,
    COALESCE(round((100 * p.done / NULLIF(p.total, 0))::numeric, 1)::text || '%', '') AS done,
    COALESCE((now() - a.query_start)::text, '') AS running_for
FROM p
LEFT JOIN pg_database d ON d.oid = p.datid
LEFT JOIN pg_stat_activity a ON a.pid = p.pid
ORDER BY a.query_start NULLS LAST, p.pid
LIMIT 50;
