//! `GET /api/statistics`: the signed-in player's own statistics; guests are asked to sign in.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use time::OffsetDateTime;

use crate::app::AppState;
use crate::auth::MaybeSession;
use crate::db::{matches, mistakes, ratings};
use crate::error::AppError;
use crate::history::statistics::{Accumulator, PlayerStatistics};
use crate::tables::messages as msg;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/statistics", get(statistics))
        .route("/api/ratings", get(player_ratings))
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
