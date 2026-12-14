use super::*;
use std::collections::BTreeSet;

/// The SQL query names `DbClient` exposes under another method name.
const METHOD_FOR: &[(&str, &str)] = &[("pg_stat_statements_top", "top_statements")];

/// Each named query in `queries/*.sql`, its text without comments and
/// string literals (a view's name in a string isn't a read of it).
fn named_queries() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../queries");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("queries/")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "sql"))
        .collect();
    files.sort();
    let mut queries = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("read");
        let mut current: Option<(String, String)> = None;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("--! ") {
                queries.extend(current.take());
                let name = rest.split([' ', ':']).next().unwrap_or_default();
                current = Some((name.to_string(), String::new()));
            } else if let Some((_, sql)) = current.as_mut() {
                sql.push_str(line);
                sql.push('\n');
            }
        }
        queries.extend(current);
    }
    queries
        .into_iter()
        .map(|(name, sql)| (name, bare(&sql)))
        .collect()
}

/// `sql` without `-- comments` and 'string literals' ('' inside one closes
/// and reopens it, which comes to the same).
fn bare(sql: &str) -> String {
    let code: Vec<&str> = sql
        .lines()
        .map(|line| line.split("--").next().unwrap_or_default())
        .collect();
    code.join("\n")
        .split('\'')
        .step_by(2)
        .collect::<Vec<_>>()
        .join(" ")
}

fn reads_sessions(sql: &str) -> bool {
    [
        "pg_stat_activity",
        "pg_stat_progress_",
        "pg_stat_statements",
    ]
    .iter()
    .any(|view| {
        sql.match_indices(view).any(|(at, _)| {
            // pg_stat_statements_status etc. are query names, not views;
            // pg_stat_progress_ is a prefix on purpose.
            *view == "pg_stat_progress_"
                || !sql[at + view.len()..]
                    .starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
        })
    })
}

#[test]
fn every_query_reading_other_sessions_is_listed_and_nothing_else() {
    let queries = named_queries();
    assert!(queries.len() > 30, "found {} queries", queries.len());
    let derived: BTreeSet<&str> = queries
        .iter()
        .filter(|(_, sql)| reads_sessions(sql))
        .map(|(name, _)| {
            METHOD_FOR
                .iter()
                .find(|(sql, _)| sql == name)
                .map_or(name.as_str(), |(_, method)| method)
        })
        .collect();
    let listed: BTreeSet<&str> = HIDDEN_WITHOUT_READ_ALL_STATS.iter().copied().collect();
    assert_eq!(
        derived, listed,
        "queries/*.sql and HIDDEN_WITHOUT_READ_ALL_STATS disagree"
    );
}

#[test]
fn names_in_strings_and_comments_dont_count() {
    let reads = |sql: &str| reads_sessions(&bare(sql));
    assert!(!reads("SELECT 1 -- pg_stat_activity\nFROM pg_class"));
    assert!(!reads("WHERE name IN ('pg_stat_statements.track', 'x')"));
    assert!(!reads("WHERE q = 'it''s pg_stat_activity'"));
    assert!(reads("SELECT 1 FROM pg_stat_activity"));
    assert!(reads("FROM pg_stat_progress_vacuum"));
    assert!(reads(
        "WHERE 'a' = 'b' AND pid IN (SELECT pid FROM pg_stat_activity)"
    ));
    assert!(!reads("pg_stat_statements_status"));
}

#[test]
fn the_answer_maps_to_sessions() {
    assert_eq!(Sessions::from_read_all_stats(true), Sessions::All);
    assert_eq!(Sessions::from_read_all_stats(false), Sessions::OwnOnly);
    assert!(hides_other_sessions("active_connections"));
    assert!(!hides_other_sessions("database_sizes"));
}
