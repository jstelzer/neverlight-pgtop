//! The top bar's sample: the server's figures, and its WAL counter where
//! the server has one. Aurora refuses `pg_stat_get_wal()` (behind
//! `pg_stat_wal`) outright, so WAL is asked in a query of its own, and only
//! of a server that isn't Aurora (#68).

use crate::cancel::Session;
use crate::db::{DbClient, TopBarInfo};
use crate::sessions::Sessions;
use neverlight_pgtop_queries::queries::top_bar_query::{
    server_kind, sessions_visible, top_bar_info, wal_written,
};
use std::error::Error;

/// One top bar sample.
#[derive(Debug, Clone)]
pub struct TopBarSample {
    pub info: TopBarInfo,
    /// WAL bytes written since the stats were reset; None on Aurora.
    pub wal_bytes: Option<i64>,
    /// Whether the server is Aurora.
    pub aurora: bool,
    /// What this role sees of other sessions: asked every sample, so a
    /// grant made while neverlight-pgtop runs shows at the next one.
    pub sessions: Sessions,
}

impl DbClient {
    /// Whether the server is Aurora: asked once, on `session`, then kept.
    pub(crate) async fn is_aurora(&self, session: &Session) -> Result<bool, Box<dyn Error>> {
        if let Some(aurora) = self.aurora.get() {
            return Ok(*aurora);
        }
        let aurora = server_kind().bind(session).one().await?;
        Ok(*self.aurora.get_or_init(|| aurora))
    }

    /// The top bar's figures, on one pooled session.
    pub async fn top_bar_sample(&self) -> Result<TopBarSample, Box<dyn Error>> {
        let session = self.session().await?;
        let aurora = self.is_aurora(&session).await?;
        let info = top_bar_info().bind(&session).one().await?;
        let sessions =
            Sessions::from_read_all_stats(sessions_visible().bind(&session).one().await?);
        let wal_bytes = if aurora {
            None
        } else {
            let written = wal_written().bind(&session).one().await?;
            Some(i64::try_from(written)?)
        };
        Ok(TopBarSample {
            info,
            wal_bytes,
            aurora,
            sessions,
        })
    }
}
