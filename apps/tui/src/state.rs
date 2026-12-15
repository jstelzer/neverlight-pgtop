//! The App's plain state: the top bar's figures, the tabs, search.

// Connection info for the top bar
#[derive(Debug, Clone)]
pub struct ConnectionInfo {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub version: Option<String>,
    /// Transactions, rows read (`tup_returned`: scanned, not sent to
    /// clients) and WAL bytes per second between the last two samples
    /// (#31); none until there are two.
    pub tps: Option<f64>,
    pub qps: Option<f64>,
    pub wal_per_s: Option<f64>,
    /// The last sample: the server's clock, then the three counters.
    pub last_sample: Option<(f64, [Option<f64>; 3])>,
    pub cache_hit_ratio: Option<f64>,         // Cache hit percentage
    pub db_size_mb: Option<f64>,              // Database size in MB
    pub total_connections: Option<i32>,       // Total connections
    pub replication_lag_seconds: Option<i32>, // Replication lag for replicas
    /// How the last session neverlight-pgtop checked reaches the server: at connect
    /// (`verify_session`), then each top bar sample. None until known.
    pub transport: Option<Transport>,
    /// Why the last top bar sample failed (credentials, the server gone);
    /// cleared by the next one that doesn't.
    pub problem: Option<String>,
    /// What the role sees of other sessions, from the last sample (#67).
    pub sessions: neverlight_pgtop_core::sessions::Sessions,
}

/// Whether a session is encrypted, as `pg_stat_ssl` reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Tls,
    Plaintext,
}

impl Transport {
    pub fn from_ssl(ssl: bool) -> Self {
        if ssl { Self::Tls } else { Self::Plaintext }
    }
}

impl ConnectionInfo {
    /// The top bar's word for a role that can't see other sessions in full.
    pub fn sessions_span(&self) -> Option<ratatui::text::Span<'static>> {
        use ratatui::style::{Color, Modifier, Style};
        (self.sessions == neverlight_pgtop_core::sessions::Sessions::OwnOnly).then(|| {
            let style = Style::default().fg(Color::Black).bg(Color::Yellow);
            ratatui::text::Span::styled(
                " limited: no pg_read_all_stats ",
                style.add_modifier(Modifier::BOLD),
            )
        })
    }

    /// The line over a pane whose rows hide other sessions from this role:
    /// what's missing, and the grant that shows it.
    pub fn sessions_notice(&self, query: crate::catalog::PredefinedQuery) -> Option<String> {
        use neverlight_pgtop_core::sessions::{Sessions, fix, hides_other_sessions};
        (self.sessions == Sessions::OwnOnly && hides_other_sessions(query.key())).then(|| {
            format!(
                "⚠ other sessions' queries and state hidden: {}",
                fix(&self.user)
            )
        })
    }

    /// The top bar's word on a failed sample, right after who and where.
    pub fn problem_span(&self) -> Option<ratatui::text::Span<'static>> {
        use ratatui::style::{Color, Modifier, Style};
        let problem = self.problem.as_ref()?;
        let style = Style::default().fg(Color::White).bg(Color::Red);
        Some(ratatui::text::Span::styled(
            format!(" {problem} "),
            style.add_modifier(Modifier::BOLD),
        ))
    }

    /// The top bar's marker for a plaintext session: anyone on the path can
    /// read the traffic, credentials included. TLS needs no marker.
    pub fn transport_span(&self) -> Option<ratatui::text::Span<'static>> {
        use ratatui::style::{Color, Modifier, Style};
        (self.transport == Some(Transport::Plaintext)).then(|| {
            let style = Style::default().fg(Color::White).bg(Color::Red);
            ratatui::text::Span::styled(" PLAINTEXT ", style.add_modifier(Modifier::BOLD))
        })
    }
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
            transport: None,
            problem: None,
            sessions: neverlight_pgtop_core::sessions::Sessions::All,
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
