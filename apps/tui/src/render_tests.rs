//! The UI drawn into a buffer: every tab and every Queries-modal entry shows
//! its query by name with its columns, and every catalog query is reachable
//! from somewhere in the UI.

use crate::app::App;
use crate::query_system::{PredefinedQuery, QueryResult};
use pgtop_core::config::{RemoteConfig, SessionLimits, TimingConfig, TlsConfig};
use pgtop_core::db::DbClient;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn remote() -> RemoteConfig {
    RemoteConfig {
        name: "render".to_string(),
        host: "localhost".to_string(),
        port: 5432,
        user: "postgres".to_string(),
        database: "postgres".to_string(),
        tls: TlsConfig::default(),
        limits: SessionLimits::default(),
        timing: TimingConfig::default(),
    }
}

/// An App with no database behind it: the pool connects lazily, and
/// nothing here queries.
fn app(remote: &RemoteConfig) -> App<'static> {
    let client = DbClient::new(remote, "unused").expect("pool");
    App::new("render test", client, remote)
}

/// A result for `query` as its rows would arrive: one row of `cell` per
/// column, with the generated row type's column names.
fn canned(query: PredefinedQuery, cell: &str) -> QueryResult {
    let fields = crate::catalog::field_metadata(query);
    QueryResult::success(
        vec![vec![cell.to_string(); fields.len()]],
        query.name().to_string(),
        fields.to_vec(),
    )
}

/// The screen as text, one line per row.
fn draw(app: &mut App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(240, 60)).expect("terminal");
    terminal.draw(|f| crate::ui::draw(f, app)).expect("draw");
    let buffer = terminal.backend().buffer();
    let width = buffer.area.width as usize;
    buffer
        .content
        .chunks(width)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The query's name, its first column's header (as much of it as a narrow
/// column shows) and the cell value are all on screen.
fn assert_shown(screen: &str, query: PredefinedQuery, cell: &str) {
    assert!(
        screen.contains(query.name()),
        "{} not on screen:\n{screen}",
        query.name()
    );
    let fields = crate::catalog::field_metadata(query);
    let first: String = fields[0].name.chars().take(8).collect();
    assert!(
        screen.contains(&first),
        "{}: header {first} not on screen:\n{screen}",
        query.name()
    );
    assert!(
        screen.contains(cell),
        "{}: row not on screen:\n{screen}",
        query.name()
    );
}

#[test]
fn every_tab_pane_shows_its_query() {
    let remote = remote();
    for (tab, queries) in [
        PredefinedQuery::main_tab_queries(),
        PredefinedQuery::activity_tab_queries(),
        PredefinedQuery::stats_tab_queries(),
    ]
    .into_iter()
    .enumerate()
    {
        let mut app = app(&remote);
        app.tabs.index = tab;
        for (i, query) in queries.iter().enumerate() {
            app.query_results
                .insert(*query, canned(*query, &format!("cell{tab}{i}")));
        }
        let screen = draw(&mut app);
        for (i, query) in queries.iter().enumerate() {
            assert_shown(&screen, *query, &format!("cell{tab}{i}"));
        }
    }
}

#[test]
fn every_modal_query_shows_in_the_queries_tab() {
    let remote = remote();
    for (i, query) in PredefinedQuery::modal_queries().iter().enumerate() {
        let mut app = app(&remote);
        app.tabs.index = 3;
        app.query_modal_index = i;
        app.query_results
            .insert(*query, canned(*query, "modalcell"));
        assert_shown(&draw(&mut app), *query, "modalcell");
    }
}

#[test]
fn every_catalog_query_is_reachable() {
    let shown: Vec<PredefinedQuery> = [
        PredefinedQuery::main_tab_queries(),
        PredefinedQuery::activity_tab_queries(),
        PredefinedQuery::stats_tab_queries(),
        PredefinedQuery::modal_queries(),
    ]
    .concat();
    for query in PredefinedQuery::ALL {
        assert!(
            shown.contains(query),
            "{} is in the catalog but on no tab or modal",
            query.name()
        );
    }
}
