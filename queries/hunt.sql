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

-- Foreign keys whose columns lead no valid, non-partial index on the
-- referencing table: deleting or updating a referenced row scans the
-- whole table for references. Partitions' copies of a partitioned
-- table's key (conparentid) are its own. Sizes and the referenced table's
-- updates and deletes cover every partition: pg_partition_tree() has no
-- rows for a table that isn't partitioned, which falls back to its own.
--! hunt_fk_unindexed
WITH fk AS (
    SELECT c.conname, c.conrelid, c.confrelid, c.conkey,
           (SELECT array_agg(k ORDER BY k) FROM unnest(c.conkey) k) AS keys
    FROM pg_constraint c
    JOIN pg_class r ON r.oid = c.conrelid
    JOIN pg_namespace n ON n.oid = r.relnamespace
    WHERE c.contype = 'f'
      AND c.conparentid = 0
      AND n.nspname NOT IN ('pg_catalog', 'information_schema')
      AND n.nspname !~ '^pg_toast'
)
SELECT
    fk.conname::text AS constraint_name,
    fk.conrelid::regclass::text AS table_name,
    fk.confrelid::regclass::text AS referenced_table,
    (SELECT string_agg(a.attname::text, ', ' ORDER BY k.ord)
     FROM unnest(fk.conkey) WITH ORDINALITY AS k(attnum, ord)
     JOIN pg_attribute a ON a.attrelid = fk.conrelid AND a.attnum = k.attnum) AS columns,
    COALESCE((SELECT sum(pg_table_size(p.relid))
              FROM pg_partition_tree(fk.conrelid) p WHERE p.isleaf),
             pg_table_size(fk.conrelid))::bigint AS table_bytes,
    COALESCE((SELECT sum(s.n_tup_upd + s.n_tup_del)
              FROM pg_partition_tree(fk.confrelid) p
              JOIN pg_stat_all_tables s ON s.relid = p.relid),
             (SELECT s.n_tup_upd + s.n_tup_del FROM pg_stat_all_tables s
              WHERE s.relid = fk.confrelid), 0)::bigint AS referenced_changes
FROM fk
WHERE NOT EXISTS (
    SELECT 1
    FROM pg_index i
    WHERE i.indrelid = fk.conrelid
      AND i.indisvalid
      AND i.indpred IS NULL
      AND i.indnkeyatts >= cardinality(fk.conkey)
      AND (SELECT array_agg(i.indkey[s] ORDER BY i.indkey[s])
           FROM generate_series(0, cardinality(fk.conkey) - 1) s) = fk.keys
)
ORDER BY table_bytes DESC, table_name, constraint_name;

-- Pairs of valid indexes on one table where one adds nothing: the same
-- definition twice ('duplicate'), or a plain btree whose key columns lead
-- another btree's ('prefix'). `dropped` is the one that adds nothing: in
-- a duplicate the one that isn't the primary key, a constraint's or
-- unique, else the newer. A partition's index belongs to its partitioned
-- index, so only that one is compared; sizes and scans cover every
-- partition (or the index's own, for one that isn't partitioned).
--! hunt_index_overlap
WITH ix AS (
    SELECT
        i.indexrelid, i.indrelid, i.indisunique, i.indisprimary,
        i.indnkeyatts, i.indnatts,
        i.indkey, i.indclass, i.indcollation, i.indoption,
        pg_get_expr(i.indexprs, i.indrelid) AS exprs,
        pg_get_expr(i.indpred, i.indrelid) AS pred,
        c.relam,
        EXISTS (SELECT 1 FROM pg_constraint k WHERE k.conindid = i.indexrelid) AS constrained
    FROM pg_index i
    JOIN pg_class c ON c.oid = i.indexrelid
    JOIN pg_class t ON t.oid = i.indrelid
    JOIN pg_namespace n ON n.oid = t.relnamespace
    WHERE i.indisvalid
      AND i.indislive
      AND n.nspname NOT IN ('pg_catalog', 'information_schema')
      AND n.nspname !~ '^pg_toast'
      AND NOT EXISTS (SELECT 1 FROM pg_inherits h WHERE h.inhrelid = i.indexrelid)
),
pairs AS (
    SELECT 'duplicate' AS overlap, a.*, b.indexrelid AS kept
    FROM ix a
    JOIN ix b ON b.indrelid = a.indrelid AND b.indexrelid <> a.indexrelid
    WHERE a.relam = b.relam
      AND a.indkey::text = b.indkey::text
      AND a.indclass::text = b.indclass::text
      AND a.indcollation::text = b.indcollation::text
      AND a.indoption::text = b.indoption::text
      AND a.exprs IS NOT DISTINCT FROM b.exprs
      AND a.pred IS NOT DISTINCT FROM b.pred
      AND (a.indisprimary, a.constrained, a.indisunique, b.indexrelid)
          < (b.indisprimary, b.constrained, b.indisunique, a.indexrelid)
    UNION ALL
    SELECT 'prefix', a.*, b.indexrelid
    FROM ix a
    JOIN ix b ON b.indrelid = a.indrelid AND b.indexrelid <> a.indexrelid
    JOIN pg_am am ON am.oid = a.relam AND am.amname = 'btree'
    WHERE b.relam = a.relam
      AND NOT a.indisunique
      AND NOT a.constrained
      AND a.indnatts = a.indnkeyatts
      AND a.indnkeyatts < b.indnkeyatts
      AND a.exprs IS NULL
      AND b.exprs IS NULL
      AND a.pred IS NOT DISTINCT FROM b.pred
      AND NOT EXISTS (
          SELECT 1 FROM generate_series(0, a.indnkeyatts - 1) s
          WHERE a.indkey[s] <> b.indkey[s]
             OR a.indclass[s] <> b.indclass[s]
             OR a.indcollation[s] <> b.indcollation[s]
             OR a.indoption[s] <> b.indoption[s])
)
SELECT
    p.overlap::text AS overlap,
    p.indrelid::regclass::text AS table_name,
    p.indexrelid::regclass::text AS dropped,
    p.kept::regclass::text AS kept,
    pg_get_indexdef(p.indexrelid) AS dropped_definition,
    pg_get_indexdef(p.kept) AS kept_definition,
    COALESCE((SELECT sum(pg_relation_size(t.relid))
              FROM pg_partition_tree(p.indexrelid) t WHERE t.isleaf),
             pg_relation_size(p.indexrelid))::bigint AS dropped_bytes,
    COALESCE((SELECT sum(s.idx_scan)
              FROM pg_partition_tree(p.indexrelid) t
              JOIN pg_stat_all_indexes s ON s.indexrelid = t.relid),
             (SELECT s.idx_scan FROM pg_stat_all_indexes s
              WHERE s.indexrelid = p.indexrelid), 0)::bigint AS dropped_scans,
    p.constrained AS dropped_constrained
FROM pairs p
ORDER BY dropped_bytes DESC, table_name, dropped;

-- Tables with autovacuum thresholds of their own (switched off entirely
-- is hunt_autovacuum_off's), their values or the server's where unset,
-- and what the table has: the rule decides whether they can trigger.
-- live_rows is -1 for a table never analyzed.
--! hunt_autovacuum_thresholds
WITH t AS (
    SELECT c.oid, c.reltuples, c.reloptions,
           (n.nspname || '.' || c.relname)::text AS table_name
    FROM pg_class c
    JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE c.relkind IN ('r', 'm')
      AND EXISTS (SELECT 1 FROM unnest(c.reloptions) o
                  WHERE o ~ '^autovacuum_(vacuum|analyze)_')
      AND NOT ('autovacuum_enabled=false' = ANY (c.reloptions))
),
o AS (
    SELECT t.*,
           (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o
            WHERE split_part(o, '=', 1) = 'autovacuum_vacuum_threshold') AS vt,
           (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o
            WHERE split_part(o, '=', 1) = 'autovacuum_vacuum_scale_factor') AS vsf,
           (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o
            WHERE split_part(o, '=', 1) = 'autovacuum_analyze_threshold') AS at,
           (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o
            WHERE split_part(o, '=', 1) = 'autovacuum_analyze_scale_factor') AS asf,
           (SELECT split_part(o, '=', 2) FROM unnest(t.reloptions) o
            WHERE split_part(o, '=', 1) = 'autovacuum_vacuum_insert_threshold') AS it
    FROM t
)
SELECT
    o.table_name,
    array_to_string(ARRAY(SELECT x FROM unnest(o.reloptions) x
                          WHERE x ~ '^autovacuum_' ORDER BY x), ', ') AS options,
    o.reltuples::float8 AS live_rows,
    COALESCE(s.n_dead_tup, 0)::bigint AS dead_rows,
    COALESCE(s.n_mod_since_analyze, 0)::bigint AS changed_since_analyze,
    COALESCE(o.vt, current_setting('autovacuum_vacuum_threshold'))::float8 AS vacuum_threshold,
    COALESCE(o.vsf, current_setting('autovacuum_vacuum_scale_factor'))::float8
        AS vacuum_scale_factor,
    COALESCE(o.at, current_setting('autovacuum_analyze_threshold'))::float8 AS analyze_threshold,
    COALESCE(o.asf, current_setting('autovacuum_analyze_scale_factor'))::float8
        AS analyze_scale_factor,
    COALESCE(o.it, current_setting('autovacuum_vacuum_insert_threshold'))::float8
        AS insert_threshold,
    current_setting('autovacuum_vacuum_threshold')::float8 AS default_vacuum_threshold,
    current_setting('autovacuum_vacuum_scale_factor')::float8 AS default_vacuum_scale_factor,
    current_setting('autovacuum_analyze_threshold')::float8 AS default_analyze_threshold,
    current_setting('autovacuum_analyze_scale_factor')::float8 AS default_analyze_scale_factor
FROM o
LEFT JOIN pg_stat_all_tables s ON s.relid = o.oid
ORDER BY o.table_name;

-- SECURITY DEFINER functions with no search_path of their own: they run
-- with their owner's privileges under the caller's search_path, so an
-- object the caller puts earlier on it runs as the owner. An extension's
-- are reported too, naming it: the fix is its maintainer's, the risk is
-- the server's. A NULL proacl is the default: EXECUTE for PUBLIC.
--! hunt_definer_functions
SELECT
    (n.nspname || '.' || p.proname || '(' || pg_get_function_identity_arguments(p.oid) || ')')
        AS function_name,
    pg_get_userbyid(p.proowner)::text AS owner,
    COALESCE((SELECT r.rolsuper FROM pg_roles r WHERE r.oid = p.proowner), false)
        AS owner_superuser,
    (p.proacl IS NULL
     OR EXISTS (SELECT 1 FROM aclexplode(p.proacl) a
                WHERE a.grantee = 0 AND a.privilege_type = 'EXECUTE')) AS public_execute,
    COALESCE((SELECT e.extname::text FROM pg_depend d
              JOIN pg_extension e ON e.oid = d.refobjid
              WHERE d.classid = 'pg_proc'::regclass AND d.objid = p.oid
                AND d.refclassid = 'pg_extension'::regclass AND d.deptype = 'e'), '')
        AS extension
FROM pg_proc p
JOIN pg_namespace n ON n.oid = p.pronamespace
WHERE p.prosecdef
  AND NOT EXISTS (SELECT 1 FROM unnest(p.proconfig) c WHERE c LIKE 'search_path=%')
  AND n.nspname NOT IN ('pg_catalog', 'information_schema')
ORDER BY function_name;

-- Schemas where PUBLIC, every role, can create objects: one put there can
-- capture a name another role's search_path resolves.
--! hunt_public_create
SELECT
    n.nspname::text AS schema_name,
    pg_get_userbyid(n.nspowner)::text AS owner
FROM pg_namespace n
WHERE EXISTS (SELECT 1 FROM aclexplode(n.nspacl) a
              WHERE a.grantee = 0 AND a.privilege_type = 'CREATE')
ORDER BY schema_name;

-- Roles that can log in with SUPERUSER or BYPASSRLS, other than the one
-- the cluster was created with (oid 10).
--! hunt_privileged_logins
SELECT
    r.rolname::text AS role_name,
    r.rolsuper AS superuser,
    r.rolbypassrls AS bypass_rls,
    r.rolname = current_user AS is_current
FROM pg_roles r
WHERE r.rolcanlogin
  AND (r.rolsuper OR r.rolbypassrls)
  AND r.oid <> 10
ORDER BY role_name;

-- Tables, views and sequences granted to PUBLIC, a schema at a time:
-- whether any grant changes data or holds locks (anything but SELECT and
-- REFERENCES), every object named, and each privilege counted. A
-- grant reaches PUBLIC only if PUBLIC can also use the schema: whether it
-- can is reported, not assumed. An extension's objects are left out: its
-- grants are its design (pg_stat_statements grants SELECT to PUBLIC).
--! hunt_public_grants
WITH g AS (
    SELECT
        n.nspname::text AS schema_name,
        c.relname::text AS object_name,
        a.privilege_type::text AS privilege
    FROM pg_class c
    JOIN pg_namespace n ON n.oid = c.relnamespace
    CROSS JOIN LATERAL aclexplode(c.relacl) a
    WHERE a.grantee = 0
      AND c.relkind IN ('r', 'p', 'v', 'm', 'f', 'S')
      AND n.nspname NOT IN ('pg_catalog', 'information_schema')
      AND n.nspname !~ '^pg_toast'
      AND NOT EXISTS (SELECT 1 FROM pg_depend d
                      WHERE d.classid = 'pg_class'::regclass AND d.objid = c.oid
                        AND d.deptype = 'e')
),
counted AS (
    SELECT schema_name, privilege, count(*) AS objects
    FROM g
    GROUP BY schema_name, privilege
)
SELECT
    g.schema_name,
    bool_or(g.privilege NOT IN ('SELECT', 'REFERENCES')) AS writes,
    (SELECT string_agg(k.privilege || '=' || k.objects, ', ' ORDER BY k.privilege)
     FROM counted k
     WHERE k.schema_name = g.schema_name) AS by_privilege,
    count(DISTINCT g.object_name)::bigint AS objects,
    string_agg(DISTINCT g.object_name, ', ' ORDER BY g.object_name) AS object_names,
    EXISTS (SELECT 1 FROM pg_namespace n CROSS JOIN LATERAL aclexplode(n.nspacl) a
            WHERE n.nspname = g.schema_name AND a.grantee = 0
              AND a.privilege_type = 'USAGE') AS public_schema_usage
FROM g
GROUP BY g.schema_name
ORDER BY g.schema_name;

-- Checkpoints since the checkpointer's statistics were reset: timed ones
-- (checkpoint_timeout) against requested ones (max_wal_size reached, a
-- CHECKPOINT command, a base backup), and the settings that decide which.
--! hunt_checkpoints
SELECT
    num_timed::bigint AS timed,
    num_requested::bigint AS requested,
    COALESCE(stats_reset::text, '') AS since,
    current_setting('max_wal_size') AS max_wal_size,
    current_setting('checkpoint_timeout') AS checkpoint_timeout
FROM pg_stat_checkpointer;

-- Temp files written per database since its statistics were reset. A
-- database never reset has no start to count from: window_known is false,
-- and nothing pretends to know the rate.
--! hunt_temp_files
SELECT
    datname::text AS database_name,
    temp_files::bigint AS temp_files,
    temp_bytes::bigint AS temp_bytes,
    stats_reset IS NOT NULL AS window_known,
    COALESCE(extract(epoch FROM now() - stats_reset), 0)::float8 AS window_seconds,
    COALESCE(stats_reset::text, '') AS since,
    current_setting('work_mem') AS work_mem,
    current_setting('log_temp_files') AS log_temp_files
FROM pg_stat_database
WHERE datname IS NOT NULL
  AND temp_bytes > 0
ORDER BY temp_bytes DESC;

-- What a query may use for each sort or hash, how many sessions may run at
-- once, and the shared buffers taken first: weighed against the host's
-- memory, which SQL can't see (the remote's `memory`). As this session
-- sees them: a role's own work_mem shows for that role.
--! hunt_memory
SELECT
    pg_size_bytes(current_setting('work_mem')) AS work_mem_bytes,
    current_setting('work_mem') AS work_mem,
    current_setting('hash_mem_multiplier')::float8 AS hash_mem_multiplier,
    current_setting('max_connections')::bigint AS max_connections,
    pg_size_bytes(current_setting('shared_buffers')) AS shared_buffers_bytes,
    current_setting('shared_buffers') AS shared_buffers;
