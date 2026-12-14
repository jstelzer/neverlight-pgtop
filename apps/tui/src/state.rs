//! The App's plain state: the top bar's figures, the tabs, search.

// Connection info for the top bar
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub version: Option<String>,
    /// Transactions, rows returned and WAL bytes per second between the last
    /// two samples (#31); none until there are two.
    pub tps: Option<f64>,
    pub qps: Option<f64>,
    pub wal_per_s: Option<f64>,
    /// The last sample: the server's clock, then the three counters.
    pub last_sample: Option<(f64, [f64; 3])>,
    pub cache_hit_ratio: Option<f64>,         // Cache hit percentage
    pub db_size_mb: Option<f64>,              // Database size in MB
    pub total_connections: Option<i32>,       // Total connections
    pub replication_lag_seconds: Option<i32>, // Replication lag for replicas
}

impl Default for ConnectionInfo {
    fn default() -> Self {
        Self {
            host: "unknown".to_string(),
            port: 5432,
            database: "unknown".to_string(),
            user: "unknown".to_string(),
            version: None,
            tps: None,
            qps: None,
            wal_per_s: None,
            last_sample: None,
            cache_hit_ratio: None,
            db_size_mb: None,
            total_connections: None,
            replication_lag_seconds: None,
        }
    }
}

#[derive(Clone)]
pub struct TabsState {
    pub titles: Vec<String>,
    pub index: usize,
}

impl TabsState {
    pub fn new(titles: Vec<String>) -> TabsState {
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

// Simplified search state
#[derive(Debug, Default)]
pub struct SearchState {
    pub mode: bool,
    pub input: String,
    pub results: Vec<usize>,
    pub cursor: usize,
}

impl SearchState {
    pub fn clear(&mut self) {
        self.mode = false;
        self.input.clear();
        self.results.clear();
        self.cursor = 0;
    }

    pub fn is_active(&self) -> bool {
        !self.input.is_empty()
    }
}
