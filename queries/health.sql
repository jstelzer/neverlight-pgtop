--! wraparound_risk
-- Transaction ID and multixact age, per database and for this database's
-- oldest tables, against autovacuum's forced-freeze point and the ~2^31
-- hard stop. Nearing the stop shuts writes down.
WITH limits AS (
    SELECT current_setting('autovacuum_freeze_max_age')::float8 AS freeze_max,
           current_setting('autovacuum_multixact_freeze_max_age')::float8 AS mxid_freeze_max
),
objects AS (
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
SELECT o.kind, o.name, o.xid_age,
       round((100 * o.xid_age / l.freeze_max)::numeric, 1) AS pct_of_freeze_max,
       round((100 * o.xid_age / 2147483648.0)::numeric, 1) AS pct_of_wraparound,
       o.mxid_age,
       round((100 * o.mxid_age / l.mxid_freeze_max)::numeric, 1) AS mxid_pct_of_freeze_max
FROM objects o, limits l
ORDER BY o.xid_age DESC;

--! replication_slots
-- Every slot and the WAL it's keeping: an inactive slot keeps WAL until the
-- disk fills (wal_status lost: it already broke the consumer).
SELECT
    slot_name::text AS slot_name,
    slot_type,
    COALESCE(database::text, '') AS database,
    active,
    COALESCE((now() - inactive_since)::text, '') AS inactive_for,
    COALESCE(wal_status, '') AS wal_status,
    COALESCE(pg_wal_lsn_diff(
        CASE WHEN pg_is_in_recovery() THEN pg_last_wal_receive_lsn() ELSE pg_current_wal_lsn() END,
        restart_lsn), 0)::bigint AS retained_bytes,
    COALESCE(pg_size_pretty(safe_wal_size), 'no limit') AS safe_wal_size,
    COALESCE(age(xmin)::bigint, 0) AS xmin_age,
    COALESCE(age(catalog_xmin)::bigint, 0) AS catalog_xmin_age
FROM pg_replication_slots
ORDER BY retained_bytes DESC;

--! xmin_horizon
-- Everything that keeps vacuum from removing dead rows, oldest first:
-- snapshots held by backends, slots, prepared transactions, standbys with
-- hot_standby_feedback. The oldest one sets the horizon.
SELECT kind, holder, xmin_age, detail
FROM (
    SELECT 'backend' AS kind, pid::text AS holder, age(backend_xmin)::bigint AS xmin_age,
           concat_ws(' | ', usename, state, left(query, 80)) AS detail
    FROM pg_stat_activity
    WHERE backend_xmin IS NOT NULL
      AND backend_type <> 'walsender'
      AND pid <> pg_backend_pid()
    UNION ALL
    SELECT 'slot xmin', slot_name::text, age(xmin)::bigint, slot_type
    FROM pg_replication_slots
    WHERE xmin IS NOT NULL
    UNION ALL
    SELECT 'slot catalog_xmin', slot_name::text, age(catalog_xmin)::bigint, slot_type
    FROM pg_replication_slots
    WHERE catalog_xmin IS NOT NULL
    UNION ALL
    SELECT 'prepared xact', gid, age(transaction)::bigint, concat_ws(' | ', owner, database)
    FROM pg_prepared_xacts
    UNION ALL
    SELECT 'standby feedback', concat_ws(' ', application_name, client_addr),
           age(backend_xmin)::bigint, state
    FROM pg_stat_replication
    WHERE backend_xmin IS NOT NULL
) holders
ORDER BY xmin_age DESC
LIMIT 20;

--! prepared_xacts
-- Two-phase transactions prepared and never committed or rolled back: they
-- hold their locks and the xmin horizon across restarts.
SELECT
    gid,
    age(transaction)::bigint AS xid_age,
    (now() - prepared)::text AS prepared_for,
    owner::text AS owner,
    database::text AS database
FROM pg_prepared_xacts
ORDER BY prepared;

--! wait_events
-- What active backends are waiting on right now. No wait event means
-- running on CPU.
SELECT
    COALESCE(wait_event_type, 'CPU') AS wait_event_type,
    COALESCE(wait_event, 'running') AS wait_event,
    count(*)::bigint AS backends,
    min(pid) AS example_pid,
    COALESCE(max(now() - query_start)::text, '') AS longest
FROM pg_stat_activity
WHERE state = 'active'
  AND pid <> pg_backend_pid()
GROUP BY 1, 2
ORDER BY backends DESC, 1, 2;
