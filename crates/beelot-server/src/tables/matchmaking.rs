//! Quick matches: players are seated at the public tables of their variant; a table starts when full, or with bots
//! once its wait is over.

use beelot_game::Variant;
use time::OffsetDateTime;
use uuid::Uuid;

use super::messages as msg;
use super::registry::{Access, TableRegistry};
use super::{Status, TableKind, required_name};
use crate::error::AppError;

/// How busy the public lobby is (US-229).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LobbyActivity {
    /// The humans seated at public tables that wait for players.
    pub waiting: usize,
    /// The public tables in play with at least one human.
    pub tables: usize,
    /// The human players with an open stream at a seat, at any table (US-247): no name, no table.
    pub online: usize,
}

impl TableRegistry {
    /// The players waiting and the tables in play among the public tables, from the summaries the tables publish: no lock
    /// is taken, but every public table is read, so callers keep the answer for a while.
    pub fn lobby_activity(&self) -> LobbyActivity {
        let mut activity = LobbyActivity {
            waiting: 0,
            tables: 0,
            online: self.connected_players(),
        };
        for id in self.public_ids() {
            let Some(handle) = self.handle(id) else {
                continue;
            };
            let published = handle.published();
            let humans = published
                .summary
                .humans
                .iter()
                .filter(|human| **human)
                .count();
            match published.summary.status {
                Status::WaitingForPlayers => activity.waiting += humans,
                Status::InProgress if humans > 0 => activity.tables += 1,
                Status::InProgress => {}
            }
        }
        activity
    }

    /// The public tables of the variant still waiting for players, fullest first, then those whose bots come first.
    pub fn open_public_tables(&self, variant: Variant) -> Vec<Uuid> {
        let mut open: Vec<(usize, OffsetDateTime, Uuid)> = Vec::new();
        for id in self.public_ids() {
            let Some(handle) = self.handle(id) else {
                continue;
            };
            let summary = handle.published().summary.clone();
            if summary.variant == variant
                && summary.status == Status::WaitingForPlayers
                && summary.seated < 4
                && let Some(bot_fill_at) = summary.bot_fill_at
            {
                open.push((summary.seated, bot_fill_at, id));
            }
        }
        open.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        open.into_iter().map(|(_, _, id)| id).collect()
    }

    /// Seats a player at that public table; the fourth player starts the match.
    pub async fn join_public(
        &self,
        id: Uuid,
        name: &str,
        account: Option<Uuid>,
    ) -> Result<Access, AppError> {
        let name = required_name(name)?;
        let handle = self
            .handle(id)
            .filter(|handle| handle.kind == TableKind::Public)
            .ok_or_else(|| AppError::conflict("table-closed", msg::TABLE_CLOSED))?;
        self.seat(&handle, id, name, account).await
    }

    /// Seats the player at the fullest open table of the variant, or opens a new one.
    pub async fn quick_match(
        &self,
        name: &str,
        variant: Variant,
        account: Option<Uuid>,
    ) -> Result<Access, AppError> {
        let name = required_name(name)?;
        let _one_at_a_time = self.matchmaking.lock().await;
        for id in self.open_public_tables(variant) {
            // Bots may have filled the table meanwhile: that refusal is normal. A server failure is logged (US-290).
            match self.join_public(id, &name, account).await {
                Ok(access) => return Ok(access),
                Err(AppError::Internal(error)) => {
                    tracing::warn!(%error, "error.type" = crate::error::error_kind(&error), "could not join a public table");
                }
                Err(_) => {}
            }
        }
        self.open_public(&name, variant, account)
    }
}
