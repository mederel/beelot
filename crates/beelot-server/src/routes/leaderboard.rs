//! `GET /api/leaderboard`: the best-rated players of a variant, all-time or in a season (US-230), and the signed-in player's
//! own place.
//! `GET` and `PUT /api/leaderboard/visibility`: whether the signed-in player is hidden from it (US-069).

use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use super::ApiJson;
use crate::app::AppState;
use crate::auth::MaybeSession;
use crate::db::ratings::{self, LEADERBOARD_SIZE, MIN_MATCHES};
use crate::error::AppError;
use crate::season::Season;
use crate::tables::messages as msg;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/leaderboard", get(leaderboard))
        .route(
            "/api/leaderboard/visibility",
            get(visibility).put(set_visibility),
        )
}

#[derive(Debug, Deserialize)]
struct VariantQuery {
    variant: Option<String>,
    /// `all` (the default), `current` or a season's name such as `2026-Q4`.
    season: Option<String>,
}

/// A season the page can show: its name and the instants between which its matches ended.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SeasonInfo {
    id: String,
    #[serde(with = "time::serde::rfc3339")]
    starts_at: time::OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    ends_at: time::OffsetDateTime,
    current: bool,
}

impl SeasonInfo {
    fn new(season: Season, now: Season) -> Self {
        Self {
            id: season.to_string(),
            starts_at: season.start(),
            ends_at: season.end(),
            current: season == now,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    rank: i64,
    name: String,
    rating: i32,
    matches: i32,
}

/// The signed-in player's own place: a rank once they are listed, and why not before.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Mine {
    rating: i32,
    matches: i32,
    hidden: bool,
    rank: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Leaderboard {
    variant: String,
    size: i64,
    min_matches: i32,
    /// The season the rows are of; none for the all-time ranking.
    season: Option<SeasonInfo>,
    /// The seasons to choose from, the current one first.
    seasons: Vec<SeasonInfo>,
    rows: Vec<Row>,
    mine: Option<Mine>,
}

async fn leaderboard(
    State(state): State<AppState>,
    session: MaybeSession,
    Query(query): Query<VariantQuery>,
) -> Result<Json<Leaderboard>, AppError> {
    let variant = match query.variant.as_deref() {
        None | Some("CLASSIC") => "CLASSIC",
        Some("CONTREE") => "CONTREE",
        Some("BELA") => "BELA",
        Some("BULGARIAN") => "BULGARIAN",
        Some("KLABERJASS") => "KLABERJASS",
        Some("KLAVERJAS") => "KLAVERJAS",
        Some("BAZAR_BLOT") => "BAZAR_BLOT",
        Some("PILOTTA") => "PILOTTA",
        Some("SCHIEBER") => "SCHIEBER",
        Some("COIFFEUR") => "COIFFEUR",
        Some(_) => return Err(AppError::BadRequest),
    };
    let now = Season::of(state.clock.now());
    let season = match query.season.as_deref() {
        None | Some("all") => None,
        Some("current") => Some(now),
        Some(name) => match Season::parse(name) {
            // A season that has not begun has no matches: it is not a place to look.
            Some(season) if season <= now => Some(season),
            _ => return Err(AppError::BadRequest),
        },
    };
    let entries = match season {
        // The all-time top and the current season's change with every match: they are cached. A past season is final and
        // is read from its index.
        None => {
            let pool = state.pool.clone();
            state
                .leaderboards
                .get(variant, move || {
                    let pool = pool.clone();
                    async move { ratings::top(&pool, variant).await }
                })
                .await?
        }
        Some(season) if season == now => {
            let pool = state.pool.clone();
            state
                .leaderboards
                .get(&format!("{season}/{variant}"), move || {
                    let pool = pool.clone();
                    async move { ratings::top_in_season(&pool, variant, season).await }
                })
                .await?
        }
        Some(season) => {
            std::sync::Arc::new(ratings::top_in_season(&state.pool, variant, season).await?)
        }
    };
    let mut rows: Vec<Row> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        // Equal ratings share a rank.
        let rank = match (
            index.checked_sub(1).map(|previous| &entries[previous]),
            rows.last(),
        ) {
            (Some(previous), Some(row)) if previous.rating == entry.rating => row.rank,
            _ => index as i64 + 1,
        };
        rows.push(Row {
            rank,
            name: entry.name.clone(),
            rating: entry.rating.round() as i32,
            matches: entry.matches,
        });
    }
    // The current season, then the past ones that rated a match, newest first.
    let mut seasons: Vec<Season> = ratings::seasons(&state.pool)
        .await?
        .into_iter()
        .filter(|listed| *listed != now)
        .collect();
    seasons.push(now);
    let seasons: Vec<SeasonInfo> = seasons
        .into_iter()
        .rev()
        .map(|season| SeasonInfo::new(season, now))
        .collect();
    let mut mine = None;
    if let Some(account) = session.account()
        && let Some(own) = match season {
            None => ratings::of_variant(&state.pool, account, variant).await?,
            Some(season) => {
                ratings::of_variant_in_season(&state.pool, account, variant, season).await?
            }
        }
    {
        let hidden = ratings::is_hidden(&state.pool, account).await?;
        let listed = !hidden && own.matches >= MIN_MATCHES;
        let rank = if listed {
            let above = match season {
                None => ratings::listed_above(&state.pool, variant, own.glicko.rating).await?,
                Some(season) => {
                    ratings::listed_above_in_season(&state.pool, variant, season, own.glicko.rating)
                        .await?
                }
            };
            Some(above + 1)
        } else {
            None
        };
        mine = Some(Mine {
            rating: own.glicko.rating.round() as i32,
            matches: own.matches,
            hidden,
            rank,
        });
    }
    Ok(Json(Leaderboard {
        variant: variant.to_string(),
        size: LEADERBOARD_SIZE,
        min_matches: MIN_MATCHES,
        season: season.map(|season| SeasonInfo::new(season, now)),
        seasons,
        rows,
        mine,
    }))
}

#[derive(Debug, Serialize, Deserialize)]
struct Visibility {
    hidden: bool,
}

fn signed_in(session: &MaybeSession) -> Result<uuid::Uuid, AppError> {
    session.account().ok_or(AppError::Unauthorized {
        code: "sign-in-required",
        message: msg::SIGN_IN_LEADERBOARD,
    })
}

async fn visibility(
    State(state): State<AppState>,
    session: MaybeSession,
) -> Result<Json<Visibility>, AppError> {
    let account = signed_in(&session)?;
    Ok(Json(Visibility {
        hidden: ratings::is_hidden(&state.pool, account).await?,
    }))
}

async fn set_visibility(
    State(state): State<AppState>,
    session: MaybeSession,
    ApiJson(body): ApiJson<Visibility>,
) -> Result<Json<Visibility>, AppError> {
    let account = signed_in(&session)?;
    ratings::set_hidden(&state.pool, account, body.hidden).await?;
    // Hiding takes effect at once: the cached tops are read again.
    for variant in [
        "CLASSIC",
        "CONTREE",
        "BELA",
        "BULGARIAN",
        "KLABERJASS",
        "KLAVERJAS",
        "BAZAR_BLOT",
        "PILOTTA",
        "SCHIEBER",
    ] {
        state.leaderboards.invalidate(variant);
        state
            .leaderboards
            .invalidate(&format!("{}/{variant}", Season::of(state.clock.now())));
    }
    Ok(Json(body))
}
