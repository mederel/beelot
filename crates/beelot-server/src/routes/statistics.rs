//! `GET /api/statistics`: the signed-in player's own statistics; guests are asked to sign in.

use crate::tables::finished::RoundHand;
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use beelot_game::{Team, Variant};
use serde::Serialize;
use time::OffsetDateTime;

use super::ApiJson;
use super::hands::{WhatIfRequest, answer_what_if, private};
use crate::app::AppState;
use crate::auth::MaybeSession;
use crate::db::{match_hands, matches, mistakes, ratings};
use crate::error::AppError;
use crate::history::statistics::{Accumulator, PlayerStatistics};
use crate::privacy::retention::HAND_RETENTION;
use crate::tables::messages as msg;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/statistics", get(statistics))
        .route("/api/ratings", get(player_ratings))
        .route("/api/matches/{id}", get(score_sheet))
        .route("/api/matches/{id}/rounds/{round}", get(round_cards))
        .route(
            "/api/matches/{id}/rounds/{round}/what-if",
            post(round_what_if),
        )
}

/// How far back the mistakes' chart goes.
const MISTAKE_WEEKS: i64 = 26;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct StatisticsView {
    #[serde(flatten)]
    statistics: PlayerStatistics,
    mistakes: MistakeStatistics,
}

/// The costly cards of the rounds played alone (US-243): the weeks that have analysed rounds, the kinds of mistake by
/// how often they happen, and how many rounds were analysed.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MistakeStatistics {
    weeks: Vec<MistakeWeek>,
    kinds: Vec<MistakeKind>,
    analysed_rounds: i64,
    /// The analysed rounds whose time budget ran out before every card was examined.
    partial_rounds: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MistakeWeek {
    /// The Monday of the week, as a date in UTC.
    week: String,
    rounds: i64,
    costly: i64,
    points_lost: i64,
}

#[derive(Debug, Serialize)]
struct MistakeKind {
    reason: String,
    count: i64,
}

async fn mistake_statistics(
    state: &AppState,
    account: uuid::Uuid,
) -> Result<MistakeStatistics, AppError> {
    let since = state.clock.now() - time::Duration::weeks(MISTAKE_WEEKS);
    let weeks = mistakes::weekly(&state.pool, account, since).await?;
    let kinds = mistakes::kinds(&state.pool, account, since).await?;
    let partial_rounds = mistakes::partial_rounds(&state.pool, account, since).await?;
    Ok(MistakeStatistics {
        analysed_rounds: weeks.iter().map(|week| week.rounds).sum(),
        partial_rounds,
        weeks: weeks
            .into_iter()
            .map(|week| MistakeWeek {
                week: week.week.to_string(),
                rounds: week.rounds,
                costly: week.costly,
                points_lost: week.points_lost,
            })
            .collect(),
        kinds: kinds
            .into_iter()
            .map(|kind| MistakeKind {
                reason: kind.reason,
                count: kind.count,
            })
            .collect(),
    })
}

async fn statistics(
    State(state): State<AppState>,
    session: MaybeSession,
) -> Result<Json<StatisticsView>, AppError> {
    let account = session.account().ok_or(AppError::Unauthorized {
        code: "sign-in-required",
        message: msg::SIGN_IN_STATISTICS,
    })?;
    // One page of matches at a time: a long history is never in memory whole.
    let mut statistics = Accumulator::new(account);
    let mut after = None;
    loop {
        let page = matches::played_by_page(&state.pool, account, after, matches::PAGE).await?;
        for stored in &page {
            statistics.add(stored);
        }
        if page.len() < matches::PAGE {
            return Ok(Json(StatisticsView {
                statistics: statistics.finish(),
                mistakes: mistake_statistics(&state, account).await?,
            }));
        }
        after = page.last().map(|last| (last.ended_at, last.id));
    }
}

/// One match round by round (US-276), from the side of the player who asks.
#[derive(Debug, Serialize)]
struct ScoreSheet {
    variant: &'static str,
    rounds: Vec<SheetRound>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SheetRound {
    /// Whether the round's cards are still kept, so that it can be replayed.
    replay: bool,
    /// "us" or "them"; none in an individual match, which has no team.
    taker: Option<&'static str>,
    trump: &'static str,
    contract_value: Option<i32>,
    coinched: bool,
    made: bool,
    us: i32,
    them: i32,
    /// An individual match: every seat's deal, in seat order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    seats: Vec<SheetSeat>,
}

#[derive(Debug, Serialize)]
struct SheetSeat {
    name: String,
    prediction: i32,
    points: i32,
}

/// The match, for an account that held a seat in it; anything else is the same `404`.
async fn played_by(
    state: &AppState,
    session: &MaybeSession,
    id: &str,
) -> Result<(uuid::Uuid, matches::StoredMatch), AppError> {
    let account = session.account().ok_or(AppError::Unauthorized {
        code: "sign-in-required",
        message: msg::SIGN_IN_STATISTICS,
    })?;
    let id = uuid::Uuid::parse_str(id).map_err(|_| AppError::NotFound)?;
    let stored = matches::played(&state.pool, account, id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok((account, stored))
}

/// The cards of the match's rounds that may still be shown: none once their retention has passed, purged or not.
async fn kept_cards(
    state: &AppState,
    stored: &matches::StoredMatch,
) -> Result<Vec<(i32, RoundHand)>, AppError> {
    if stored.ended_at < state.clock.now() - HAND_RETENTION {
        return Ok(Vec::new());
    }
    Ok(match_hands::of_match(&state.pool, stored.id).await?)
}

/// `GET /api/matches/{id}`: the match round by round.
async fn score_sheet(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
) -> Result<Json<ScoreSheet>, AppError> {
    let (account, stored) = played_by(&state, &session, &id).await?;
    let kept: Vec<i32> = kept_cards(&state, &stored)
        .await?
        .into_iter()
        .map(|(round, _)| round)
        .collect();
    Ok(Json(sheet_of(account, stored, &kept)))
}

async fn cards_of_round(
    state: &AppState,
    session: &MaybeSession,
    id: &str,
    round: i32,
) -> Result<(matches::StoredMatch, RoundHand), AppError> {
    let (_, stored) = played_by(state, session, id).await?;
    let hand = kept_cards(state, &stored)
        .await?
        .into_iter()
        .find(|(number, _)| *number == round)
        .map(|(_, hand)| hand)
        .ok_or(AppError::NotFound)?;
    Ok((stored, hand))
}

/// One round's cards, with the players' names in seat order.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RoundCards {
    variant: Variant,
    players: Vec<String>,
    #[serde(flatten)]
    hand: RoundHand,
    /// Whether another card can be tried at any place of the round.
    what_if: bool,
}

async fn round_cards(
    State(state): State<AppState>,
    session: MaybeSession,
    Path((id, round)): Path<(String, i32)>,
) -> Result<Response, AppError> {
    let (stored, hand) = cards_of_round(&state, &session, &id, round).await?;
    let what_if = hand.record(stored.variant).validate().is_ok();
    let view = RoundCards {
        variant: stored.variant,
        players: stored.seats.into_iter().map(|seat| seat.name).collect(),
        hand,
        what_if,
    };
    Ok(private(Json(view)))
}

async fn round_what_if(
    State(state): State<AppState>,
    session: MaybeSession,
    Path((id, round)): Path<(String, i32)>,
    ApiJson(request): ApiJson<WhatIfRequest>,
) -> Result<Response, AppError> {
    let (stored, hand) = cards_of_round(&state, &session, &id, round).await?;
    answer_what_if(&state, hand.record(stored.variant), request).await
}

fn sheet_of(account: uuid::Uuid, stored: matches::StoredMatch, kept: &[i32]) -> ScoreSheet {
    let mine = stored
        .seats
        .iter()
        .find(|seat| seat.account == Some(account))
        .and_then(|seat| seat.team);
    let rounds = stored
        .rounds
        .iter()
        .enumerate()
        .map(|(number, round)| {
            let (us, them) = match mine {
                Some(Team::EastWest) => (round.east_west_points, round.north_south_points),
                _ => (round.north_south_points, round.east_west_points),
            };
            SheetRound {
                replay: kept.contains(&(number as i32)),
                taker: round
                    .declaring_team
                    .map(|team| if Some(team) == mine { "us" } else { "them" }),
                trump: crate::tables::messages::trump_name(round.trump),
                contract_value: round.contract_value,
                coinched: round.coinched,
                made: round.contract_made,
                us,
                them,
                seats: stored
                    .seats
                    .iter()
                    .zip(&round.seats)
                    .map(|(seat, deal)| SheetSeat {
                        name: seat.name.clone(),
                        prediction: deal.prediction,
                        points: deal.points,
                    })
                    .collect(),
            }
        })
        .collect();
    ScoreSheet {
        variant: matches::variant_code(stored.variant),
        rounds,
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RatingPoint {
    #[serde(with = "time::serde::rfc3339")]
    rated_at: OffsetDateTime,
    rating: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct VariantRating {
    variant: String,
    rating: i32,
    deviation: i32,
    matches: i32,
    history: Vec<RatingPoint>,
}

#[derive(Debug, Serialize)]
struct Ratings {
    ratings: Vec<VariantRating>,
}

/// `GET /api/ratings`: the signed-in player's Glicko-2 rating in each variant, with how it changed.
async fn player_ratings(
    State(state): State<AppState>,
    session: MaybeSession,
) -> Result<Json<Ratings>, AppError> {
    let account = session.account().ok_or(AppError::Unauthorized {
        code: "sign-in-required",
        message: msg::SIGN_IN_RATING,
    })?;
    let current = ratings::of(&state.pool, account).await?;
    let history = ratings::history(&state.pool, account).await?;
    let ratings = current
        .into_iter()
        .map(|stored| VariantRating {
            rating: stored.glicko.rating.round() as i32,
            deviation: stored.glicko.deviation.round() as i32,
            matches: stored.matches,
            history: history
                .iter()
                .filter(|point| point.variant == stored.variant)
                .map(|point| RatingPoint {
                    rated_at: point.rated_at,
                    rating: point.rating.round() as i32,
                })
                .collect(),
            variant: stored.variant,
        })
        .collect();
    Ok(Json(Ratings { ratings }))
}
