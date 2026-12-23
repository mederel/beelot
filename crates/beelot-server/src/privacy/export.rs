//! The data a player downloads: their account, their security events and their matches, newest first, in format
//! `beelot-export-3`. Other players appear by the names shown in the history; no account id but the player's own is
//! ever part of it, and of the passkey only its dates. A player may download it once an hour; each download is
//! recorded as an `EXPORT` event, which sets the next.

use std::net::IpAddr;

use crate::tables::finished::RoundHand;
use serde::Serialize;
use sqlx::MySqlPool;
use std::collections::HashMap;
use time::OffsetDateTime;
use uuid::Uuid;

use super::retention::HAND_RETENTION;
use crate::db::match_hands;
use crate::db::matches::{self, difficulty_code, mode_code, team_code, variant_code};
use crate::db::{accounts, events as events_db, mistakes as mistakes_db, passkeys};
use crate::privacy::events::{EventType, Outcome, SecurityEvents};
use crate::tables::messages::trump_name;

pub const FORMAT: &str = "beelot-export-3";
const INTERVAL: time::Duration = time::Duration::hours(1);

/// Times as ISO-8601 instants in UTC.
mod instant {
    use serde::Serializer;
    use time::OffsetDateTime;
    use time::format_description::well_known::Rfc3339;

    pub fn serialize<S: Serializer>(
        time: &OffsetDateTime,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&time.format(&Rfc3339).map_err(serde::ser::Error::custom)?)
    }

    pub mod option {
        use super::*;

        pub fn serialize<S: Serializer>(
            time: &Option<OffsetDateTime>,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            match time {
                Some(time) => super::serialize(time, serializer),
                None => serializer.serialize_none(),
            }
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataExport {
    pub format: &'static str,
    #[serde(with = "instant")]
    pub exported_at: OffsetDateTime,
    pub account: Account,
    pub security_events: Vec<Event>,
    pub matches: Vec<Match>,
    /// The tables in progress that are saved with a seat of this account (US-169).
    pub saved_tables: Vec<SavedTable>,
    /// The costly cards of the rounds played alone, as the progress chart reads them (US-243).
    pub mistake_rounds: Vec<MistakeRound>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MistakeRound {
    #[serde(with = "instant")]
    pub played_at: OffsetDateTime,
    pub variant: String,
    pub complete: bool,
    pub cards: Vec<MistakeCard>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MistakeCard {
    pub trick: i32,
    pub position: i32,
    pub points_lost: i32,
    pub reason: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedTable {
    pub table_id: Uuid,
    #[serde(with = "instant")]
    pub last_activity: OffsetDateTime,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: Uuid,
    pub display_name: String,
    #[serde(with = "instant")]
    pub created_at: OffsetDateTime,
    #[serde(with = "instant")]
    pub last_sign_in_at: OffsetDateTime,
    /// The look the account chose (US-235): null for the default.
    pub avatar: Option<String>,
    pub card_faces: Option<String>,
    pub passkey: Option<Passkey>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Passkey {
    #[serde(with = "instant")]
    pub created_at: OffsetDateTime,
    #[serde(with = "instant::option")]
    pub last_used_at: Option<OffsetDateTime>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub r#type: String,
    pub outcome: String,
    /// A keyed token of the address (US-129), not the address.
    pub ip_token: Option<String>,
    #[serde(with = "instant")]
    pub occurred_at: OffsetDateTime,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    #[serde(with = "instant")]
    pub ended_at: OffsetDateTime,
    pub mode: &'static str,
    pub variant: &'static str,
    pub difficulty: Option<&'static str>,
    pub announcements: bool,
    pub all_trumps: bool,
    pub target: i32,
    /// Absent from an individual match (US-222), as is every team below.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub your_team: Option<&'static str>,
    pub north_south_score: i32,
    pub east_west_score: i32,
    pub won: bool,
    pub seats: Vec<Seat>,
    pub rounds: Vec<Round>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Seat {
    pub position: usize,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<&'static str>,
    pub bot: bool,
    /// An individual match: the seat's total and place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<i32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundSeat {
    pub prediction: i32,
    pub points: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declaring_team: Option<&'static str>,
    /// An individual match: each seat's prediction and points, in seat order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub seats: Vec<RoundSeat>,
    pub trump: &'static str,
    pub contract_value: Option<i32>,
    pub coinched: bool,
    pub contract_made: bool,
    pub capot_team: Option<&'static str>,
    pub belote_team: Option<&'static str>,
    pub north_south_points: i32,
    pub east_west_points: i32,
    pub north_south_announcements: i32,
    pub east_west_announcements: i32,
    /// Coiffeur (US-221): the cell of the slate the round filled; absent in the other variants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coiffeur_cell: Option<&'static str>,
    /// The round's cards, while they are kept (US-276).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cards: Option<RoundHand>,
}

/// The export, or the minutes left before the next one.
pub enum Export {
    Ready(Box<DataExport>),
    TooSoon { minutes_left: i64 },
}

/// The account's data now; `None` when the account is gone.
pub async fn export(
    pool: &MySqlPool,
    events: &SecurityEvents,
    account_id: Uuid,
    ip: Option<IpAddr>,
    now: OffsetDateTime,
) -> sqlx::Result<Option<Export>> {
    if let Some(last) = events_db::last_export(pool, account_id).await? {
        let next = last + INTERVAL;
        if next > now {
            let seconds = (next - now).whole_seconds();
            return Ok(Some(Export::TooSoon {
                minutes_left: (seconds + 59) / 60,
            }));
        }
    }
    let Some(account) = accounts::find(pool, account_id).await? else {
        return Ok(None);
    };
    let passkey = passkeys::dates(pool, account_id).await?;
    let event_rows = events_db::of_account(pool, account_id).await?;
    let played = matches::played_by(pool, account_id).await?;
    let saved_tables = crate::db::tables::of_account(pool, account_id).await?;
    let mistake_rounds = mistakes_db::rounds_of(pool, account_id)
        .await
        .map_err(|error| sqlx::Error::Protocol(error.to_string()))?;
    let mut cards = HashMap::new();
    for stored in played
        .iter()
        .filter(|stored| stored.ended_at >= now - HAND_RETENTION)
    {
        for (round, hand) in match_hands::of_match(pool, stored.id).await? {
            cards.insert((stored.id, round), hand);
        }
    }
    let export = DataExport {
        format: FORMAT,
        exported_at: now,
        account: Account {
            id: account.id,
            display_name: account.display_name,
            created_at: account.created_at,
            last_sign_in_at: account.last_sign_in_at,
            avatar: account.avatar,
            card_faces: account.card_faces,
            passkey: passkey.map(|(created_at, last_used_at)| Passkey {
                created_at,
                last_used_at,
            }),
        },
        saved_tables: saved_tables
            .into_iter()
            .map(|(table_id, last_activity)| SavedTable {
                table_id,
                last_activity,
            })
            .collect(),
        mistake_rounds: mistake_rounds
            .into_iter()
            .map(|round| MistakeRound {
                played_at: round.played_at,
                variant: round.variant,
                complete: round.complete,
                cards: round
                    .cards
                    .into_iter()
                    .map(|card| MistakeCard {
                        trick: card.trick,
                        position: card.position,
                        points_lost: card.points_lost,
                        reason: card.reason,
                    })
                    .collect(),
            })
            .collect(),
        security_events: event_rows
            .into_iter()
            .map(|row| Event {
                r#type: row.r#type,
                outcome: row.outcome,
                ip_token: row.ip_token,
                occurred_at: row.occurred_at,
            })
            .collect(),
        matches: played
            .into_iter()
            .filter_map(|stored| {
                let own = stored
                    .seats
                    .iter()
                    .find(|seat| seat.account == Some(account_id))?;
                let team = own.team;
                let won = match stored.winning_team {
                    Some(winner) => team == Some(winner),
                    None => own.place == Some(1),
                };
                Some(Match {
                    ended_at: stored.ended_at,
                    mode: mode_code(stored.mode),
                    variant: variant_code(stored.variant),
                    difficulty: stored.difficulty.map(difficulty_code),
                    announcements: stored.announcements,
                    all_trumps: stored.all_trumps,
                    target: stored.target,
                    your_team: team.map(team_code),
                    north_south_score: stored.north_south_score,
                    east_west_score: stored.east_west_score,
                    won,
                    seats: stored
                        .seats
                        .iter()
                        .enumerate()
                        .map(|(position, seat)| Seat {
                            position,
                            name: seat.name.clone(),
                            team: seat.team.map(team_code),
                            bot: seat.bot,
                            score: seat.score,
                            place: seat.place,
                        })
                        .collect(),
                    rounds: stored
                        .rounds
                        .iter()
                        .enumerate()
                        .map(|(number, round)| Round {
                            cards: cards.remove(&(stored.id, number as i32)),
                            declaring_team: round.declaring_team.map(team_code),
                            seats: round
                                .seats
                                .iter()
                                .map(|seat| RoundSeat {
                                    prediction: seat.prediction,
                                    points: seat.points,
                                })
                                .collect(),
                            trump: trump_name(round.trump),
                            contract_value: round.contract_value,
                            coinched: round.coinched,
                            contract_made: round.contract_made,
                            capot_team: round.capot_team.map(team_code),
                            belote_team: round.belote_team.map(team_code),
                            north_south_points: round.north_south_points,
                            east_west_points: round.east_west_points,
                            north_south_announcements: round.north_south_announcements,
                            east_west_announcements: round.east_west_announcements,
                            coiffeur_cell: round.coiffeur_cell.map(crate::db::matches::cell_name),
                        })
                        .collect(),
                })
            })
            .collect(),
    };
    events
        .record(EventType::Export, Outcome::Success, Some(account_id), ip)
        .await;
    Ok(Some(Export::Ready(Box::new(export))))
}
