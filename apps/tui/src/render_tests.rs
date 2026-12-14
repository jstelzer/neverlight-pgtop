//! The UI drawn into a buffer: every tab of every built-in layout and every
//! Queries-modal entry shows its query by name with its columns, and every
//! catalog query is reachable from somewhere in the default layout.

use crate::app::App;
use crate::layout::{BUILT_IN, Layout};
use crate::query_system::{PredefinedQuery, QueryResult};
use pgtop_core::config::{RemoteConfig, SessionLimits, TimingConfig, TlsConfig};
use pgtop_core::db::DbClient;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

pub(crate) fn remote() -> RemoteConfig {
    RemoteConfig {
        name: "render".to_string(),
        host: "localhost".to_string(),
        port: 5432,
        user: "postgres".to_string(),
        database: "postgres".to_string(),
        tls: TlsConfig::default(),
        limits: SessionLimits::default(),
        limits_via: pgtop_core::config::LimitsVia::default(),
        auth: pgtop_core::config::Auth::default(),
        timing: TimingConfig::default(),
        layout: None,
    }
}

/// An App with no database behind it: the pool connects lazily, and
/// nothing here queries.
fn app(remote: &RemoteConfig) -> App<'static> {
    app_with(remote, "default")
}

fn layout(name: &str) -> Layout {
    crate::layout::built_in(name)
        .expect("built in")
        .expect("a valid layout")
}

pub(crate) fn app_with(remote: &RemoteConfig, name: &str) -> App<'static> {
    let client = DbClient::new(
        remote,
        pgtop_core::credentials::Password::Fixed("unused".into()),
    )
    .expect("pool");
    App::new("render test", client, remote, layout(name))
}

/// A result for `query` as its rows would arrive: one row of `cell` per
/// column, with the generated row type's column names.
pub(crate) fn canned(query: PredefinedQuery, cell: &str) -> QueryResult {
    let fields = crate::catalog::field_metadata(query);
    QueryResult::success(
        vec![vec![cell.to_string(); fields.len()]],
        query.name().to_string(),
        fields.to_vec(),
    )
}

/// The screen as text, one line per row.
pub(crate) fn draw(app: &mut App) -> String {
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
fn every_built_in_layout_shows_every_pane() {
    let remote = remote();
    for (name, _) in BUILT_IN {
        let tabs = layout(name).tabs;
        for (t, tab) in tabs.iter().enumerate() {
            let mut app = app_with(&remote, name);
            app.tabs.index = t;
            for (i, pane) in tab.panes.iter().enumerate() {
                app.query_results
                    .insert(pane.query, canned(pane.query, &format!("cell{t}{i}")));
            }
            let screen = draw(&mut app);
            assert!(
                screen.contains(&tab.title),
                "{name}: tab {} not shown",
                tab.title
            );
            for (i, pane) in tab.panes.iter().enumerate() {
                assert_shown(&screen, pane.query, &format!("cell{t}{i}"));
            }
        }
    }
}

#[test]
fn every_modal_query_shows_in_the_queries_tab() {
    let remote = remote();
    for (i, query) in PredefinedQuery::modal_queries().iter().enumerate() {
        let mut app = app(&remote);
        app.tabs.index = app.layout.tabs.len();
        app.query_modal_index = i;
        app.query_results
            .insert(*query, canned(*query, "modalcell"));
        assert_shown(&draw(&mut app), *query, "modalcell");
    }
}

#[test]
fn every_catalog_query_is_reachable() {
    let mut shown: Vec<PredefinedQuery> = PredefinedQuery::modal_queries().to_vec();
    for tab in layout("default").tabs {
        shown.extend(tab.panes.iter().map(|p| p.query));
    }
    for query in PredefinedQuery::ALL {
        assert!(
            shown.contains(query),
            "{} is in the catalog but on no tab or modal",
            query.name()
        );
    }
}

#[test]
fn a_resized_pane_is_drawn_resized() {
    let remote = remote();
    let mut app = app(&remote);
    for query in PredefinedQuery::ALL {
        app.query_results.insert(*query, canned(*query, "cell"));
    }
    let row_of = |screen: &str, title: &str| {
        screen
            .lines()
            .position(|l| l.contains(title))
            .expect("title on screen")
    };
    let before = row_of(&draw(&mut app), "Lock Info");
    for key in ['w', '^', '^'] {
        app.on_key_code(crossterm::event::KeyCode::Char(key));
    }
    let taller = draw(&mut app);
    assert!(
        taller.contains("-- LAYOUT default --"),
        "mode line:\n{taller}"
    );
    assert_eq!(
        row_of(&taller, "Lock Info"),
        before + 5,
        "two steps of 5% of 56 rows: 5.6, rounded down"
    );
}

#[test]
fn a_dragged_border_is_drawn_where_it_was_dropped() {
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let remote = remote();
    let mut app = app(&remote);
    for query in PredefinedQuery::ALL {
        app.query_results.insert(*query, canned(*query, "cell"));
    }
    let screen = draw(&mut app);
    let row_of = |screen: &str| {
        screen
            .lines()
            .position(|l| l.contains("Lock Info"))
            .expect("title on screen") as u16
    };
    let mut press = |kind, row| {
        let event = MouseEvent {
            kind,
            column: 20,
            row,
            modifiers: KeyModifiers::NONE,
        };
        crate::mouse::on_mouse(&mut app, event);
    };
    // The bottom panes' titles sit on their top border, the row under the
    // top pane's bottom edge.
    let edge = row_of(&screen) - 1;
    press(MouseEventKind::Down(MouseButton::Left), edge);
    press(MouseEventKind::Drag(MouseButton::Left), 20);
    press(MouseEventKind::Up(MouseButton::Left), 20);
    assert!(row_of(&draw(&mut app)).abs_diff(21) <= 1);
}

#[test]
fn a_plaintext_session_is_marked_in_the_top_bar() {
    use crate::state::Transport;
    let mut app = app(&remote());
    let top_line = |app: &mut App| draw(app).lines().next().unwrap_or("").to_string();
    assert!(!top_line(&mut app).contains("PLAINTEXT"), "not known yet");
    app.connection_info.transport = Some(Transport::Plaintext);
    let line = top_line(&mut app);
    assert!(
        line.starts_with("postgres@localhost:5432/postgres PLAINTEXT "),
        "{line}"
    );
    // A top bar sample over TLS clears it; one in plaintext brings it back.
    let mut sample = crate::rates::tests::top_bar(1000, 0, 0, 0);
    crate::jobs::apply_top_bar(&mut app.connection_info, &sample);
    assert!(!top_line(&mut app).contains("PLAINTEXT"));
    sample.ssl = false;
    crate::jobs::apply_top_bar(&mut app.connection_info, &sample);
    assert!(top_line(&mut app).contains("PLAINTEXT"));
}

#[test]
fn a_failed_top_bar_sample_says_why_until_one_works() {
    let mut app = app(&remote());
    let top_line = |app: &mut App| draw(app).lines().next().unwrap_or("").to_string();
    let problem = "AWS credentials expired or missing: aws sso login --profile work (x)";
    crate::jobs::apply_top_bar_sample(&mut app.connection_info, &Err(problem.to_string()));
    let line = top_line(&mut app);
    assert!(
        line.starts_with("postgres@localhost:5432/postgres AWS credentials expired or missing: aws sso login --profile work"),
        "{line}"
    );
    let sample = crate::rates::tests::top_bar(1000, 0, 0, 0);
    crate::jobs::apply_top_bar_sample(&mut app.connection_info, &Ok(vec![sample]));
    assert!(!top_line(&mut app).contains("AWS"));
}
