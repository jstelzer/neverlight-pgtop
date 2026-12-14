--! top_bar_info : (replication_lag_seconds?)
SELECT 
    -- PostgreSQL Version (shortened)
    CASE 
        WHEN position(' on ' in version()) > 0 
        THEN substring(version() from 1 for position(' on ' in version()) - 1)
        ELSE version()
    END as pg_version,
    
    -- Improved Cache Hit Ratio 
    ROUND(
        CASE 
            WHEN (blks_hit + blks_read) > 0 
            THEN (blks_hit * 100.0 / (blks_hit + blks_read))
            ELSE 100.0 
        END, 1
    ) as cache_hit_ratio,
    
    -- Connection count (from pg_stat_database)
    numbackends as active_connections,
    
    -- Database size in MB
    ROUND(pg_database_size(current_database()) / 1024.0 / 1024.0, 1) as db_size_mb,
    
    -- Session count and other useful stats
    sessions as total_sessions,
    deadlocks as total_deadlocks,
    
    -- Transactions for rate calculation
    xact_commit + xact_rollback as total_transactions,
    tup_returned as total_tuples_returned,
    
    -- Timestamps for rate calculations
    COALESCE(EXTRACT(EPOCH FROM stats_reset), 0) as stats_reset_epoch,
    EXTRACT(EPOCH FROM now()) as current_epoch,
    
    -- Replication lag in seconds (for replicas)
    CASE 
        WHEN pg_is_in_recovery() 
        THEN EXTRACT(EPOCH FROM now() - pg_last_xact_replay_timestamp())::int
        ELSE NULL 
    END as replication_lag_seconds,

    -- Whether this session is encrypted: each pooled connection negotiates
    -- TLS on its own (sslmode=prefer can fall back), so the top bar's
    -- plaintext marker follows every sample, not just the first connection
    COALESCE((SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()), false) as ssl

FROM pg_stat_database 
WHERE datname = current_database();

-- Whether the server is Aurora, which reports itself with aurora_version()
-- and refuses some of stock Postgres's statistics functions outright
-- (pg_stat_get_wal(), behind pg_stat_wal). Asked in a query of its own:
-- core decides what to run from the answer (#68).
--! server_kind
SELECT to_regproc('aurora_version') IS NOT NULL AS aurora;

-- WAL written since the stats were reset, for WAL bytes/s between two top
-- bar samples (#31): a cumulative counter. Not on Aurora (server_kind).
--! wal_written
SELECT wal_bytes FROM pg_stat_wal;

-- Whether this role reads other sessions in full: without pg_read_all_stats
-- (pg_monitor grants it) pg_stat_activity shows other sessions' queries as
-- `<insufficient privilege>` and nulls their state, times and wait events,
-- and pg_stat_statements hides other users' query text. pg_has_role never
-- fails, whatever the role may read (#67).
--! sessions_visible
SELECT pg_has_role('pg_read_all_stats', 'USAGE') AS read_all_stats;
