//! `GET /api/leaderboard`: the best-rated players of a variant, and the signed-in player's own place.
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
        .route("/api/leaderboard/seasons", get(seasons))
        .route(
            "/api/leaderboard/visibility",
            get(visibility).put(set_visibility),
        )
}

#[derive(Debug, Deserialize)]
struct VariantQuery {
    variant: Option<String>,
    /// `all` (the default), `current`, or a season written `2026-Q4` (US-230).
    season: Option<String>,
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
    /// `all`, or the season the board is of (US-230).
    season: String,
    size: i64,
    min_matches: i32,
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
        Some(_) => return Err(AppError::BadRequest),
    };
    let season = match query.season.as_deref() {
        None | Some("all") => None,
        Some("current") => Some(Season::of(state.clock.now())),
        Some(text) => Some(Season::parse(text).ok_or(AppError::BadRequest)?),
    };
    let scope = season.map_or_else(|| "all".to_string(), |season| season.to_string());
    let entries = state
        .leaderboards
        .get(&format!("{scope}:{variant}"), {
            let pool = state.pool.clone();
            let scope = scope.clone();
            move || {
                let pool = pool.clone();
                let scope = scope.clone();
                async move {
                    if scope == "all" {
                        ratings::top(&pool, variant).await
                    } else {
                        ratings::top_of_season(&pool, &scope, variant).await
                    }
                }
            }
        })
        .await?;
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
    let mut mine = None;
    if let Some(account) = session.account()
        && let Some(own) = match season {
            None => ratings::of_variant(&state.pool, account, variant).await?,
            Some(season) => {
                ratings::of_variant_in_season(&state.pool, account, &season.to_string(), variant)
                    .await?
            }
        }
    {
        let hidden = ratings::is_hidden(&state.pool, account).await?;
        let listed = !hidden && own.matches >= MIN_MATCHES;
        let rank = if listed {
            let above = match season {
                None => ratings::listed_above(&state.pool, variant, own.glicko.rating).await?,
                Some(season) => {
                    ratings::listed_above_in_season(
                        &state.pool,
                        &season.to_string(),
                        variant,
                        own.glicko.rating,
                    )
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
        season: scope,
        size: LEADERBOARD_SIZE,
        min_matches: MIN_MATCHES,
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
    // Hiding takes effect at once: the cached tops, all-time and seasonal, are read again.
    state.leaderboards.invalidate_all();
    Ok(Json(body))
}

#[derive(Debug, Serialize)]
struct Seasons {
    current: String,
    /// The current season and the past ones in which somebody was rated, newest first.
    seasons: Vec<String>,
}

/// `GET /api/leaderboard/seasons` (US-230).
async fn seasons(State(state): State<AppState>) -> Result<Json<Seasons>, AppError> {
    let current = Season::of(state.clock.now()).to_string();
    let rated = state
        .season_list
        .get("seasons", {
            let pool = state.pool.clone();
            move || {
                let pool = pool.clone();
                async move { ratings::seasons(&pool).await }
            }
        })
        .await?;
    let mut seasons: Vec<String> = rated.iter().cloned().collect();
    if !seasons.contains(&current) {
        seasons.insert(0, current.clone());
    }
    seasons.sort_unstable_by(|a, b| b.cmp(a));
    Ok(Json(Seasons { current, seasons }))
}
