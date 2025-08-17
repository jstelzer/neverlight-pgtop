--! top_bar_info
SELECT 
    -- PostgreSQL Version
    version() as pg_version,
    
    -- Cache Hit Ratio (from pg_stat_database blks_hit/blks_read)
    ROUND(
        CASE 
            WHEN (blks_hit + blks_read) > 0 
            THEN (blks_hit * 100.0 / (blks_hit + blks_read))
            ELSE 0 
        END, 2
    ) as cache_hit_ratio,
    
    -- Database Stats for TPS calculation
    xact_commit + xact_rollback as total_transactions,
    
    -- Use tup_returned as a proxy for query activity (QPS)
    tup_returned as total_tuples_returned,
    
    -- Timestamps for rate calculations
    COALESCE(EXTRACT(EPOCH FROM stats_reset), 0) as stats_reset_epoch,
    EXTRACT(EPOCH FROM now()) as current_epoch,
    
    -- Connection Info
    numbackends as active_connections,
    
    -- Additional useful stats
    sessions as total_sessions,
    deadlocks as total_deadlocks,
    temp_files as temp_files_count,
    temp_bytes as temp_bytes_total,
    
    -- WAL Stats (PostgreSQL 14+ compatible)
    COALESCE(
        (SELECT wal_bytes FROM pg_stat_wal LIMIT 1), 
        0
    ) as wal_bytes,
    COALESCE(
        (SELECT EXTRACT(EPOCH FROM stats_reset) FROM pg_stat_wal LIMIT 1),
        COALESCE(EXTRACT(EPOCH FROM stats_reset), 0)
    ) as wal_stats_reset_epoch

FROM pg_stat_database 
WHERE datname = current_database();
