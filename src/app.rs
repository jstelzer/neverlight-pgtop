use crate::pgutils::DbClient;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum PredefinedQuery {
    LockInfo,
    TableBloat,
    ActiveConnections,
    DatabaseSizes,
    LongRunningTransactions,
    IdleInTransaction,
    SlowQueries,
    HighIOTables,
    TempFileUsage,
    AutovacuumStats,
    ConfigCheck,
    BgWriterStats,
    CheckpointStats,
    IndexBloat,
    ToastUsage,
}

impl PredefinedQuery {
    pub fn all() -> &'static [PredefinedQuery] {
        &[
            PredefinedQuery::LockInfo,
            PredefinedQuery::TableBloat,
            PredefinedQuery::ActiveConnections,
            PredefinedQuery::DatabaseSizes,
            PredefinedQuery::LongRunningTransactions,
            PredefinedQuery::IdleInTransaction,
            PredefinedQuery::SlowQueries,
            PredefinedQuery::HighIOTables,
            PredefinedQuery::TempFileUsage,
            PredefinedQuery::AutovacuumStats,
            PredefinedQuery::ConfigCheck,
            PredefinedQuery::BgWriterStats,
            PredefinedQuery::CheckpointStats,
            PredefinedQuery::IndexBloat,
            PredefinedQuery::ToastUsage,
        ]
    }
}

use rand::{
    Rng,
    rngs::ThreadRng,
};
use rand::distr::Uniform;
#[derive(Clone)]
pub struct RandomSignal {
    distribution: Uniform<u64>,
    rng: ThreadRng,
}

impl Iterator for RandomSignal {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        Some(self.rng.sample(self.distribution))
    }
}

#[derive(Clone)]
pub struct SinSignal {
    x: f64,
    interval: f64,
    period: f64,
    scale: f64,
}

impl Iterator for SinSignal {
    type Item = (f64, f64);
    fn next(&mut self) -> Option<Self::Item> {
        let point = (self.x, (self.x * 1.0 / self.period).sin() * self.scale);
        self.x += self.interval;
        Some(point)
    }
}

pub struct TabsState<'a> {
    pub titles: Vec<&'a str>,
    pub index: usize,
}

impl<'a> TabsState<'a> {
    pub fn new(titles: Vec<&'a str>) -> TabsState<'a> {
        TabsState { titles, index: 0 }
    }
    pub fn next(&mut self) {
        self.index = (self.index + 1) % self.titles.len();
    }

    pub fn previous(&mut self) {
        if self.index > 0 {
            self.index -= 1;
        } else {
            self.index = self.titles.len() - 1;
        }
    }
}
use crossterm::event::KeyCode;

pub struct App<'a> {
    pub title: &'a str,
    pub should_quit: bool,
    pub tabs: TabsState<'a>,
    pub progress: f64,

    pub dbclient: DbClient,
    pub query_modal_open: bool,
    pub query_modal_index: usize,
    pub selected_query: PredefinedQuery,
    pub lock_info_rows: Option<Vec<crate::pgutils::LockInfo>>,
}


impl<'a> App<'a> {


    pub fn new(title: &'a str, dbclient: DbClient) -> App<'a> {
        App {
            title,
            should_quit: false,
            tabs: TabsState::new(vec!["Main","Activity", "Stats", "Queries"]),
            progress: 0.0,
            dbclient,
            query_modal_open: false,
            query_modal_index: 0,
            selected_query: PredefinedQuery::all()[0],
            lock_info_rows: None,
        }
    }

    pub fn on_right(&mut self) {
        self.tabs.next();
    }

    pub fn on_left(&mut self) {
        self.tabs.previous();
    }


    pub fn on_key_code(&mut self, code: KeyCode) {
        let queries = PredefinedQuery::all();
        if self.query_modal_open {
            match code {
                KeyCode::Char('j') | KeyCode::Down => {
                    if self.query_modal_index + 1 < queries.len() {
                        self.query_modal_index += 1;
                    }
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    if self.query_modal_index > 0 {
                        self.query_modal_index -= 1;
                    }
                }
                KeyCode::Enter => {
                    self.selected_query = queries[self.query_modal_index];
                    self.query_modal_open = false;
                }
                KeyCode::Esc => {
                    self.query_modal_open = false;
                }
                _ => {}
            }
        } else {
            match code {
                KeyCode::Char('q') => {
                    self.should_quit = true;
                }
                KeyCode::Char('Q') => {
                    self.query_modal_open = true;
                    self.query_modal_index = 0;
                }
                _ => {}
            }
        }
    }


    pub fn on_tick(&mut self) {
        // Update progress
        self.progress += 0.001;
        if self.progress > 1.0 {
            self.progress = 0.0;
        }
    }
}
