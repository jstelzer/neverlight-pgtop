--! invalid_indexes
-- Indexes left invalid, usually by a failed CREATE INDEX CONCURRENTLY: no
-- read uses them, and once ready (indisready) every write still maintains
-- them. building names the phase when the build is still running. This
-- database only.
SELECT
    (n.nspname || '.' || ci.relname)::text AS index,
    (n.nspname || '.' || ct.relname)::text AS on_table,
    pg_relation_size(i.indexrelid) AS size_bytes,
    pg_size_pretty(pg_relation_size(i.indexrelid)) AS size,
    i.indisready AS maintained,
    COALESCE((SELECT p.phase FROM pg_stat_progress_create_index p
              WHERE p.index_relid = i.indexrelid LIMIT 1), '') AS building,
    left(pg_get_indexdef(i.indexrelid), 200) AS definition
FROM pg_index i
JOIN pg_class ci ON ci.oid = i.indexrelid
JOIN pg_class ct ON ct.oid = i.indrelid
JOIN pg_namespace n ON n.oid = ci.relnamespace
WHERE NOT i.indisvalid
ORDER BY size_bytes DESC, index
LIMIT 50;

--! unused_indexes
-- Valid indexes never scanned since statistics were last reset (or the
-- server started), that no unique or other constraint needs: each costs
-- every write and the space, for no read. Counts are this server's only:
-- check standbys before dropping one. This database only, largest first.
SELECT
    (s.schemaname || '.' || s.indexrelname)::text AS index,
    (s.schemaname || '.' || s.relname)::text AS on_table,
    pg_relation_size(s.indexrelid) AS size_bytes,
    pg_size_pretty(pg_relation_size(s.indexrelid)) AS size,
    COALESCE((SELECT (now() - stats_reset)::text FROM pg_stat_database
              WHERE datname = current_database()), '') AS stats_since_reset,
    left(pg_get_indexdef(s.indexrelid), 200) AS definition
FROM pg_stat_user_indexes s
JOIN pg_index i ON i.indexrelid = s.indexrelid
WHERE s.idx_scan = 0
  AND i.indisvalid
  AND NOT i.indisunique
  AND NOT EXISTS (SELECT 1 FROM pg_constraint c WHERE c.conindid = s.indexrelid)
ORDER BY size_bytes DESC, index
LIMIT 50;

--! sequences_near_limit
-- Sequences past half their range, where the range ends at the sequence's
-- own limit or, sooner, at the int2/int4 column it feeds (a bigint
-- sequence behind an int4 key still overflows at 2^31). Past the limit,
-- inserts fail. last_value is NULL (and the sequence skipped) for a role
-- without USAGE or SELECT on it.
WITH seqs AS (
    SELECT
        s.schemaname, s.sequencename, s.last_value, s.increment_by,
        s.max_value, s.min_value,
        col.attname, col.relname AS table_name, col.atttypid
    FROM pg_sequences s
    JOIN pg_namespace n ON n.nspname = s.schemaname
    JOIN pg_class c ON c.relname = s.sequencename AND c.relnamespace = n.oid
    LEFT JOIN LATERAL (
        SELECT a.attname, t.relname, a.atttypid
        FROM pg_depend d
        JOIN pg_class t ON t.oid = d.refobjid
        JOIN pg_attribute a ON a.attrelid = d.refobjid AND a.attnum = d.refobjsubid
        WHERE d.classid = 'pg_class'::regclass AND d.objid = c.oid
          AND d.refclassid = 'pg_class'::regclass AND d.deptype IN ('a', 'i')
        LIMIT 1
    ) col ON true
    WHERE s.last_value IS NOT NULL
),
limits AS (
    SELECT *,
        CASE WHEN increment_by > 0
             THEN least(max_value, CASE atttypid WHEN 'int2'::regtype THEN 32767
                                                 WHEN 'int4'::regtype THEN 2147483647
                                                 ELSE max_value END)
             ELSE greatest(min_value, CASE atttypid WHEN 'int2'::regtype THEN -32768
                                                    WHEN 'int4'::regtype THEN -2147483648
                                                    ELSE min_value END)
        END AS limit_value
    FROM seqs
)
SELECT
    (schemaname || '.' || sequencename)::text AS sequence,
    COALESCE(table_name || '.' || attname, '') AS feeds,
    CASE WHEN limit_value IN (max_value, min_value) THEN 'sequence'
         ELSE format_type(atttypid, NULL) || ' column' END AS limited_by,
    last_value,
    limit_value,
    round((100 * last_value::numeric / limit_value), 1)::float8 AS pct_used
FROM limits
WHERE last_value::numeric / limit_value >= 0.5
ORDER BY pct_used DESC, sequence
LIMIT 50;

--! vacuum_overdue
-- Tables past the point where autovacuum should vacuum them, by its own
-- formula with each table's reloptions: dead tuples over threshold +
-- scale_factor * reltuples (capped by autovacuum_vacuum_max_threshold on
-- 18), or rows inserted since the last vacuum over the insert threshold.
-- (18 scales the insert threshold by unfrozen pages only, so there a table
-- can be listed a little early.) Still listed after a naptime or two means
-- autovacuum is off, starved of workers, or blocked.
WITH t AS (
    SELECT
        s.relid, s.schemaname, s.relname, s.n_dead_tup, s.n_ins_since_vacuum,
        s.last_autovacuum, s.last_vacuum,
        greatest(c.reltuples, 0) AS reltuples,
        (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_enabled') AS opt_enabled,
        (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_vacuum_threshold') AS opt_threshold,
        (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_vacuum_scale_factor') AS opt_scale,
        (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_vacuum_insert_threshold') AS opt_ins_threshold,
        (SELECT option_value FROM pg_options_to_table(c.reloptions) WHERE option_name = 'autovacuum_vacuum_insert_scale_factor') AS opt_ins_scale
    FROM pg_stat_user_tables s
    JOIN pg_class c ON c.oid = s.relid
),
thresholds AS (
    SELECT *,
        COALESCE(opt_enabled::bool, true) AND current_setting('autovacuum')::bool AS autovacuum,
        least(
            COALESCE(opt_threshold, current_setting('autovacuum_vacuum_threshold'))::float8
              + COALESCE(opt_scale, current_setting('autovacuum_vacuum_scale_factor'))::float8 * reltuples,
            COALESCE(NULLIF(current_setting('autovacuum_vacuum_max_threshold', true), '-1')::float8,
                     'Infinity'::float8)
        ) AS dead_threshold,
        COALESCE(opt_ins_threshold, current_setting('autovacuum_vacuum_insert_threshold'))::float8 AS ins_base
    FROM t
),
judged AS (
    SELECT *,
        CASE WHEN ins_base < 0 THEN NULL
             ELSE ins_base + COALESCE(opt_ins_scale, current_setting('autovacuum_vacuum_insert_scale_factor'))::float8 * reltuples
        END AS ins_threshold
    FROM thresholds
)
SELECT
    (schemaname || '.' || relname)::text AS table_name,
    autovacuum,
    n_dead_tup AS dead_tuples,
    round(dead_threshold)::bigint AS dead_threshold,
    n_ins_since_vacuum AS inserted_since_vacuum,
    COALESCE(round(ins_threshold)::bigint, -1) AS insert_threshold,
    COALESCE((now() - last_autovacuum)::text, 'never') AS since_autovacuum,
    COALESCE((now() - last_vacuum)::text, 'never') AS since_vacuum
FROM judged
WHERE n_dead_tup > dead_threshold
   OR (ins_threshold IS NOT NULL AND n_ins_since_vacuum > ins_threshold)
ORDER BY n_dead_tup / greatest(dead_threshold, 1) DESC, table_name
LIMIT 50;

--: SettingProblem()

--! config_file_access
-- Which configuration files this role may read. A function a query names
-- needs EXECUTE when the query starts, whatever its WHERE says, so neverlight-pgtop
-- asks first and runs only the queries it may (DbClient::settings_not_in_effect).
SELECT
    has_function_privilege('pg_show_all_file_settings()', 'execute') AS file_settings,
    has_function_privilege('pg_hba_file_rules()', 'execute') AS hba,
    has_function_privilege('pg_ident_file_mappings()', 'execute') AS ident;

--! settings_pending_restart : SettingProblem
-- Settings changed in the files (or by ALTER SYSTEM) that only take effect
-- after a restart. Readable by any role.
SELECT 'pending restart' AS kind, name::text AS name,
       (setting || COALESCE(' ' || unit, ''))::text AS current_value,
       '' AS detail
FROM pg_settings
WHERE pending_restart
ORDER BY name;

--! file_settings_problems : SettingProblem
-- Every postgresql.conf / postgresql.auto.conf entry not in effect, with
-- where it is: waiting for a restart, or rejected (a bad value, an unknown
-- name). Needs EXECUTE on pg_show_all_file_settings().
SELECT
    CASE WHEN s.pending_restart THEN 'pending restart' ELSE 'rejected setting' END AS kind,
    f.name,
    COALESCE(s.setting || COALESCE(' ' || s.unit, ''), '')::text AS current_value,
    concat_ws(' ', 'file: ' || f.setting, f.error,
              '(' || f.sourcefile || ':' || f.sourceline || ')') AS detail
FROM pg_show_all_file_settings() f
LEFT JOIN pg_settings s ON s.name = f.name
WHERE f.error IS NOT NULL
ORDER BY kind, f.name
LIMIT 100;

--! hba_file_problems : SettingProblem
-- pg_hba.conf lines that don't parse: the next reload keeps the old rules,
-- and a restart refuses to start. Needs EXECUTE on pg_hba_file_rules().
SELECT 'pg_hba.conf' AS kind, ('line ' || line_number)::text AS name, '' AS current_value,
       COALESCE(error, '') AS detail
FROM pg_hba_file_rules()
WHERE error IS NOT NULL
ORDER BY line_number
LIMIT 100;

--! ident_file_problems : SettingProblem
-- pg_ident.conf lines that don't parse. Needs EXECUTE on
-- pg_ident_file_mappings().
SELECT 'pg_ident.conf' AS kind, ('line ' || line_number)::text AS name, '' AS current_value,
       COALESCE(error, '') AS detail
FROM pg_ident_file_mappings()
WHERE error IS NOT NULL
ORDER BY line_number
LIMIT 100;
