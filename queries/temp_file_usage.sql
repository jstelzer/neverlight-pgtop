--! temp_file_usage
SELECT pg_stat_database.datname::text, pid, usename::text, query::text, temp_files, temp_bytes
FROM pg_stat_activity
JOIN pg_stat_database ON pg_stat_activity.datid = pg_stat_database.datid
WHERE temp_files > 0 OR temp_bytes > 0
ORDER BY temp_bytes DESC
LIMIT 10;
