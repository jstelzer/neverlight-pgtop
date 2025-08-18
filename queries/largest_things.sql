--! largest_tables
SELECT
  n.nspname::text AS schema,
  c.relname::text AS table,
  pg_total_relation_size(c.oid)::bigint AS total_bytes,
  pg_relation_size(c.oid)::bigint       AS table_bytes,
  pg_indexes_size(c.oid)::bigint        AS index_bytes,
  COALESCE(pg_total_relation_size(c.reltoastrelid),0)::bigint AS toast_bytes
FROM pg_class c
JOIN pg_namespace n ON n.oid = c.relnamespace
WHERE c.relkind IN ('r','m','p')
  AND n.nspname NOT IN ('pg_catalog','information_schema')
ORDER BY total_bytes DESC
LIMIT 50;

--! largest_indexes
SELECT
  n.nspname::text AS schema,
  c.relname::text AS index_name,
  pg_relation_size(c.oid)::bigint AS index_bytes,
  obj.relname::text AS on_relation
FROM pg_class c
JOIN pg_namespace n ON n.oid = c.relnamespace
JOIN pg_index i     ON i.indexrelid = c.oid
JOIN pg_class obj   ON obj.oid = i.indrelid
WHERE c.relkind = 'i'
ORDER BY index_bytes DESC
LIMIT 50;
