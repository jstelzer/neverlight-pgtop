-- Hunter mode's queries (#80): the raw values its rules judge, not text for
-- a pane. Each is read by one check in crates/core/src/hunt/. Queries the
-- panes already run with typed values (xmin_horizon, invalid_indexes,
-- sequences_near_limit, settings_not_in_effect) are reused as they are.

-- Where the hunt ran: the report's header.
--! hunt_context
SELECT
    current_setting('server_version') AS server_version,
    current_database()::text AS database,
    pg_is_in_recovery() AS in_recovery;

-- Every replication slot, the WAL it keeps, and the server's cap on that
-- (max_slot_wal_keep_size, in MB; -1 for none).
--! hunt_slots
SELECT
    slot_name::text AS slot_name,
    slot_type,
    active,
    COALESCE(wal_status, '') AS wal_status,
    COALESCE(pg_wal_lsn_diff(
        CASE WHEN pg_is_in_recovery() THEN pg_last_wal_receive_lsn() ELSE pg_current_wal_lsn() END,
        restart_lsn), 0)::bigint AS retained_bytes,
    (SELECT setting::bigint FROM pg_settings WHERE name = 'max_slot_wal_keep_size')
        AS keep_limit_mb
FROM pg_replication_slots
ORDER BY slot_name;

-- Whether archive_command is failing: the last failure is newer than the
-- last success. Readable by any role.
--! hunt_archiver
SELECT
    current_setting('archive_mode') AS archive_mode,
    failed_count,
    (last_failed_time IS NOT NULL
        AND (last_archived_time IS NULL OR last_failed_time > last_archived_time)) AS failing,
    COALESCE(last_failed_wal, '') AS last_failed_wal
FROM pg_stat_archiver;

-- Transaction ID and multixact ages of every database and this database's
-- ten oldest tables, with autovacuum's forced-freeze points.
--! hunt_wraparound
WITH objects AS (
    SELECT 'database' AS kind, datname::text AS name,
           age(datfrozenxid)::bigint AS xid_age, mxid_age(datminmxid)::bigint AS mxid_age
    FROM pg_database
    WHERE datallowconn
    UNION ALL
    SELECT * FROM (
        SELECT 'table', (n.nspname || '.' || c.relname)::text,
               age(c.relfrozenxid)::bigint, mxid_age(c.relminmxid)::bigint
        FROM pg_class c
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE c.relkind IN ('r', 'm', 't')
        ORDER BY age(c.relfrozenxid) DESC
        LIMIT 10
    ) oldest_tables
)
SELECT kind, name, xid_age, mxid_age,
       current_setting('autovacuum_freeze_max_age')::bigint AS freeze_max,
       current_setting('autovacuum_multixact_freeze_max_age')::bigint AS mxid_freeze_max
FROM objects
ORDER BY xid_age DESC;

-- Prepared transactions, with how long they've been prepared.
--! hunt_prepared
SELECT
    gid,
    owner::text AS owner,
    database::text AS database,
    EXTRACT(EPOCH FROM now() - prepared)::float8 AS age_seconds,
    age(transaction)::bigint AS xid_age
FROM pg_prepared_xacts
ORDER BY prepared;

-- Sequences this role can't read: sequences_near_limit skips them. The
-- CASE keeps has_sequence_privilege() off relations that aren't sequences:
-- WHERE doesn't fix the order conditions are evaluated in, and it errors
-- on anything else.
--! hunt_unreadable_sequences
SELECT count(*)::bigint AS unreadable
FROM pg_class c
WHERE CASE WHEN c.relkind = 'S' THEN NOT has_sequence_privilege(c.oid, 'SELECT, USAGE')
           ELSE false END;

-- Settings that trade away durability or switch off autovacuum, as this
-- session sees them (a role's or database's own setting included).
--! hunt_settings
SELECT
    current_setting('fsync') AS fsync,
    current_setting('full_page_writes') AS full_page_writes,
    current_setting('synchronous_commit') AS synchronous_commit,
    current_setting('autovacuum') AS autovacuum,
    current_setting('track_counts') AS track_counts;

-- Tables in this database with autovacuum switched off, for the table or
-- its TOAST table.
--! hunt_autovacuum_off
SELECT
    (n.nspname || '.' || c.relname)::text AS table_name,
    CASE WHEN 'autovacuum_enabled=false' = ANY (c.reloptions) THEN 'table' ELSE 'toast' END
        AS part
FROM pg_class c
JOIN pg_namespace n ON n.oid = c.relnamespace
WHERE c.relkind IN ('r', 'm')
  AND ('autovacuum_enabled=false' = ANY (c.reloptions)
       OR EXISTS (SELECT 1 FROM pg_class t
                  WHERE t.oid = c.reltoastrelid
                    AND 'autovacuum_enabled=false' = ANY (t.reloptions))
       OR 'toast.autovacuum_enabled=false' = ANY (c.reloptions))
ORDER BY table_name;
