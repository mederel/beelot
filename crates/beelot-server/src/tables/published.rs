//! What a table's task publishes after each change: everything a read needs, built once, so that a read touches no lock and
//! never waits for the table's bots.

use std::sync::Arc;

use beelot_game::Variant;
use beelot_table::reactions::KEPT_FOR;
use beelot_table::reactions::Reaction;
use time::OffsetDateTime;
use uuid::Uuid;

use super::stream::{Message, MomentLog, Moments, Sent};
use super::{Actor, HintInput, ReviewInput, Status, Table, TableKind};
use crate::api::snapshot::ReactionView;
use crate::api::{Snapshot, Viewer, snapshot};
use crate::error::AppError;

/// What matchmaking, the metrics and the spectator limits read of a table.
#[derive(Debug, Clone)]
pub struct Summary {
    pub variant: Variant,
    pub status: Status,
    pub seated: usize,
    /// The seats a human occupies.
    pub humans: [bool; 4],
    pub bot_fill_at: Option<OffsetDateTime>,
    pub spectators_allowed: bool,
    pub watching: u32,
    /// The accounts that hold a seat, sorted and without duplicates: what the registry's account index is kept from.
    pub accounts: Vec<Uuid>,
}

/// What a solo table's hint and review are computed from, taken when they can be asked.
#[derive(Debug, Clone)]
pub struct LocalReads {
    pub hint: Result<HintInput, beelot_table::Refusal>,
    pub review: Result<ReviewInput, beelot_table::Refusal>,
}

/// A table as of one version.
#[derive(Debug)]
pub struct Published {
    pub version: u64,
    pub summary: Summary,
    /// The snapshot each viewer gets, without reactions: those depend on the reader's clock.
    snapshots: Vec<(Viewer, Snapshot)>,
    reactions: Vec<Reaction>,
    handovers: Vec<crate::tables::Handover>,
    local: Option<LocalReads>,
    /// The finished round, as a record that can be shared (US-234).
    hand: Option<beelot_game::bot::replay::HandRecord>,
    moments: Moments,
    latest: u64,
    /// What the streams were sent at this version, made once for all of them (US-174).
    sent: std::sync::Mutex<std::collections::HashMap<Sent, Arc<Vec<Message>>>>,
    /// How many times the streams' messages were built at this version, for the tests.
    built: std::sync::atomic::AtomicUsize,
}

/// The most distinct requests of the streams that one version keeps the answers to; more are built and not kept.
const KEPT_SENT: usize = 16;

impl Published {
    pub fn of(table: &Table) -> Self {
        // Reactions are filtered at read time: the snapshot is built as of when the table was changed.
        let at = table.last_activity();
        let viewers: Vec<Viewer> = if table.kind == TableKind::Local {
            vec![Viewer::Device]
        } else {
            (0..table.lobby().seat_count())
                .map(Viewer::Seat)
                .chain([Viewer::Spectator])
                .collect()
        };
        let snapshots = viewers
            .into_iter()
            .map(|viewer| {
                let mut view = snapshot(table, viewer, at);
                view.reactions.clear();
                view.handovers.clear();
                (viewer, view)
            })
            .collect();
        let lobby = table.lobby();
        let mut humans = [false; 4];
        for (position, seat) in lobby.occupied() {
            humans[position] = seat.kind == super::SeatKind::Human;
        }
        let mut accounts: Vec<Uuid> = lobby
            .occupied()
            .filter_map(|(_, seat)| seat.account)
            .collect();
        accounts.sort_unstable();
        accounts.dedup();
        let local = (table.kind == TableKind::Local).then(|| LocalReads {
            hint: table.hint_input(Actor::Device),
            review: table.review_input(Actor::Device),
        });
        Self {
            version: table.version(),
            summary: Summary {
                variant: lobby.variant(),
                status: lobby.status(),
                seated: lobby.occupied().count(),
                humans,
                bot_fill_at: lobby.bot_fill_at(),
                spectators_allowed: lobby.spectators(),
                watching: table.watching(),
                accounts,
            },
            snapshots,
            reactions: table.kept_reactions(),
            handovers: table.kept_handovers(),
            local,
            hand: table.hand_record(),
            moments: Moments::default(),
            latest: 0,
            sent: Default::default(),
            built: Default::default(),
        }
    }

    /// With the moments the table has kept for its streams, the last numbered `latest`.
    pub fn with_moments(mut self, moments: Moments, latest: u64) -> Self {
        self.moments = moments;
        self.latest = latest;
        self
    }

    /// The moments kept for the streams, oldest first.
    pub fn moments(&self) -> &MomentLog {
        &self.moments
    }

    /// What the streams send for `request`: built by `make` for the first stream that asks, and the same for the others.
    pub fn sent(&self, request: Sent, make: impl FnOnce() -> Vec<Message>) -> Arc<Vec<Message>> {
        let mut sent = self
            .sent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(known) = sent.get(&request) {
            return known.clone();
        }
        self.built
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let made = Arc::new(make());
        if sent.len() < KEPT_SENT {
            sent.insert(request, made.clone());
        }
        made
    }

    /// How many times messages were built for the streams at this version.
    pub fn built(&self) -> usize {
        self.built.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The number of the last moment; 0 before any.
    pub fn latest_seq(&self) -> u64 {
        self.latest
    }

    /// What anyone sees of the table: a solo table's device view, or an online table's spectator view.
    pub fn public(&self) -> Option<&Snapshot> {
        self.snapshots
            .iter()
            .find(|(viewer, _)| matches!(viewer, Viewer::Device | Viewer::Spectator))
            .map(|(_, view)| view)
    }

    /// The table as `viewer` sees it at `now`: the stored snapshot with the reactions of the last 30 seconds.
    pub fn view(&self, viewer: Viewer, now: OffsetDateTime) -> Option<Snapshot> {
        let (_, stored) = self.snapshots.iter().find(|(held, _)| *held == viewer)?;
        let mut view = stored.clone();
        view.reactions = self
            .reactions
            .iter()
            .filter(|reaction| reaction.sent_at >= now - KEPT_FOR)
            .map(|reaction| ReactionView {
                sequence: reaction.sequence,
                position: reaction.position,
                reaction: reaction.reaction,
            })
            .collect();
        view.handovers = self
            .handovers
            .iter()
            .filter(|handover| handover.at > now - crate::tables::HANDOVER_KEPT_FOR)
            .map(Into::into)
            .collect();
        Some(view)
    }

    /// The input of the hint, which only a solo table gives.
    pub fn hint_input(&self) -> Result<HintInput, AppError> {
        match &self.local {
            Some(reads) => reads.hint.clone().map_err(AppError::from),
            None => Err(AppError::from(beelot_table::Refusal::NotFound)),
        }
    }

    /// The finished round as a record that can be shared (US-234).
    pub fn hand_record(&self) -> Result<beelot_game::bot::replay::HandRecord, AppError> {
        self.hand.clone().ok_or(AppError::conflict(
            "no-review",
            beelot_table::messages::NO_REVIEW,
        ))
    }

    /// The finished round of a solo table.
    pub fn review_input(&self) -> Result<ReviewInput, AppError> {
        match &self.local {
            Some(reads) => reads.review.clone().map_err(AppError::from),
            None => Err(AppError::from(beelot_table::Refusal::NotFound)),
        }
    }
}
