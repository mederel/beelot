//! Stores each finished match a signed-in player took part in.

use futures_util::future::BoxFuture;
use sqlx::MySqlPool;

use crate::db::accounts;
use crate::db::match_hands;
use crate::db::matches::{self, StoredMatch, StoredRound, StoredRoundSeat, StoredSeat};
use crate::db::tournaments;
use crate::history::rated;
use crate::tables::finished::{DELETED_PLAYER, FinishedMatch, MatchSink, Mode};
use beelot_game::Team;
use uuid::Uuid;

/// A seat taken by a signed-in player is named after their account, or "Deleted player" with no account once that
/// account is gone. A match is stored once, under its id. The history never stops a game: when it cannot be written,
/// the failure is logged and the match is left out.
#[derive(Debug, Clone)]
pub struct HistoryRecorder {
    pool: MySqlPool,
}

impl HistoryRecorder {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    async fn store(&self, finished: &FinishedMatch) -> sqlx::Result<()> {
        let mut transaction = self.pool.begin().await?;
        Self::store_in(&mut transaction, finished).await?;
        transaction.commit().await
    }

    /// Stores the match in the caller's transaction, which commits it: the saved table of a match's last move holds it too
    /// (US-169). A match already stored is left as it is.
    pub async fn store_in(
        transaction: &mut sqlx::MySqlConnection,
        finished: &FinishedMatch,
    ) -> sqlx::Result<()> {
        if matches::exists(transaction, finished.id).await? {
            return Ok(());
        }
        let mut seats = Vec::with_capacity(finished.seats.len());
        for (position, seat) in finished.seats.iter().enumerate() {
            let (mut account, mut name) = (seat.account, seat.name.clone());
            if let Some(id) = seat.account {
                // The account may have been deleted while the match was played: the seat is then anonymous.
                match accounts::find(&mut *transaction, id).await? {
                    Some(found) => name = found.display_name,
                    None => {
                        account = None;
                        name = DELETED_PLAYER.into();
                    }
                }
            }
            let standing = finished
                .standings
                .iter()
                .find(|standing| standing.seat == position);
            seats.push(StoredSeat {
                account,
                name,
                team: finished.winning_team.map(|_| Team::of(position)),
                bot: seat.bot,
                score: standing.map(|standing| standing.total as i32),
                place: standing.map(|standing| standing.place as i32),
            });
        }
        let rounds = finished
            .rounds
            .iter()
            .map(|round| {
                let result = &round.result;
                StoredRound {
                    declaring_team: finished.winning_team.map(|_| round.declaring_team),
                    seats: round.differenzler.as_ref().map_or_else(Vec::new, |deal| {
                        deal.predictions
                            .iter()
                            .zip(&deal.points)
                            .map(|(&prediction, &points)| StoredRoundSeat {
                                prediction: prediction.into(),
                                points: points.into(),
                            })
                            .collect()
                    }),
                    trump: round.trump,
                    contract_value: round.contract_value,
                    coinched: round.coinched,
                    contract_made: result.contract_made,
                    capot_team: result.capot_team,
                    belote_team: if result.north_south_belote_bonus > 0 {
                        Some(Team::NorthSouth)
                    } else if result.east_west_belote_bonus > 0 {
                        Some(Team::EastWest)
                    } else {
                        None
                    },
                    north_south_points: result.north_south_awarded,
                    east_west_points: result.east_west_awarded,
                    north_south_announcements: result.north_south_announcements,
                    east_west_announcements: result.east_west_announcements,
                    coiffeur_cell: round.coiffeur.map(|choice| choice.cell),
                }
            })
            .collect();
        // The cards are kept only when a player of the match can still ask for them (US-276).
        let replayable = seats.iter().any(|seat| seat.account.is_some());
        let stored = StoredMatch {
            id: finished.id,
            ended_at: finished.ended_at,
            mode: finished.mode,
            variant: finished.variant,
            difficulty: finished.difficulty,
            north_south_score: finished.north_south_score,
            east_west_score: finished.east_west_score,
            winning_team: finished.winning_team,
            announcements: finished.announcements,
            all_trumps: finished.all_trumps,
            target: finished.target,
            seats,
            rounds,
        };
        matches::insert(transaction, &stored).await?;
        if replayable {
            match_hands::insert(transaction, stored.id, &finished.hands).await?;
        }
        rated::apply(transaction, &stored).await?;
        Self::decide_tournament_match(transaction, &stored).await;
        Ok(())
    }

    /// A private team match between four signed-in players may decide a match of a tournament (US-232): North and South
    /// are one pair, East and West the other. A failure is logged and never costs the match its place in the history.
    async fn decide_tournament_match(
        transaction: &mut sqlx::MySqlConnection,
        stored: &StoredMatch,
    ) {
        let Some(winner) = stored.winning_team else {
            return;
        };
        if stored.mode != Mode::Private || stored.seats.len() != 4 {
            return;
        }
        let accounts: Vec<Uuid> = stored
            .seats
            .iter()
            .filter_map(|seat| seat.account)
            .collect();
        let Ok(accounts) = <[Uuid; 4]>::try_from(accounts) else {
            return;
        };
        let pairs = [[accounts[0], accounts[2]], [accounts[1], accounts[3]]];
        if let Err(error) =
            tournaments::apply_finished(transaction, stored.id, pairs, winner == Team::NorthSouth)
                .await
        {
            tracing::warn!(%error, match_id = %stored.id, "could not apply a match to its tournament");
        }
    }
}

impl MatchSink for HistoryRecorder {
    fn record(&self, finished: FinishedMatch) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            if !finished.has_signed_in_player() {
                return;
            }
            if let Err(error) = self.store(&finished).await {
                tracing::warn!(%error, match_id = %finished.id, "could not record a match in the history");
            }
        })
    }
}
