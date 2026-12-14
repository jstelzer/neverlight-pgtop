--! blocking_chains
WITH locks AS (
  SELECT
    a.pid,
    COALESCE(a.usename::text, '') AS usename,
    COALESCE(a.datname::text, '') AS datname,
    COALESCE(a.application_name::text, '') AS application_name,
    COALESCE(a.client_addr::text, '') AS client_addr,
    COALESCE(a.state::text, '') AS state,
    COALESCE(a.query::text, '') AS query,
    l.locktype,
    l.mode,
    l.granted,
    l.relation,
    l.virtualxid,
    l.transactionid
  FROM pg_locks l
  JOIN pg_stat_activity a ON a.pid = l.pid
),
waiters AS (
  SELECT * FROM locks WHERE NOT granted
),
holders AS (
  SELECT * FROM locks WHERE granted
)
SELECT
  w.pid               AS waiting_pid,
  w.usename           AS waiting_user,
  w.datname           AS waiting_db,
  w.mode              AS waiting_mode,
  h.pid               AS blocking_pid,
  h.usename           AS blocking_user,
  h.mode              AS blocking_mode,
  h.query::text       AS blocking_query
FROM waiters w
JOIN holders h
  ON (w.locktype = h.locktype)
 AND (
      (w.transactionid IS NOT NULL AND w.transactionid = h.transactionid) OR
      (w.relation      IS NOT NULL AND w.relation      = h.relation) OR
      (w.virtualxid    IS NOT NULL AND w.virtualxid    = h.virtualxid)
     )
ORDER BY w.pid;
