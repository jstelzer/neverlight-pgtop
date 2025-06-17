--! idle_in_transaction
SELECT datname::text, pid, usename::text, application_name::text, client_addr::text, state::text, xact_start::text, query::text
FROM pg_stat_activity
WHERE state = 'idle in transaction'
ORDER BY xact_start DESC;
