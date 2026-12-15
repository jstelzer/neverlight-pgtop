--! session_guards
-- What this session is held to, as the server sees it: the limits neverlight-pgtop
-- sends at connect time, and whether the connection is encrypted.
SELECT
    current_setting('application_name') AS application_name,
    current_setting('default_transaction_read_only') AS read_only,
    current_setting('transaction_read_only') AS transaction_read_only,
    current_setting('statement_timeout') AS statement_timeout,
    current_setting('lock_timeout') AS lock_timeout,
    current_setting('idle_in_transaction_session_timeout') AS idle_in_transaction_timeout,
    COALESCE(s.ssl, false) AS ssl,
    COALESCE(s.version, 'none') AS tls_version
FROM pg_stat_ssl s
WHERE s.pid = pg_backend_pid();
