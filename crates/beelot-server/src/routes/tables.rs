//! Creating, joining and playing at tables: `/api/tables` and `/api/matchmaking/quick-match`.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use beelot_game::bot::hints::CardReason;
use beelot_game::bot::mistake::Mistake;
use beelot_game::bot::review::costly_cards;
use beelot_game::match_score::default_target_for;
use beelot_game::{ClassicRules, Difficulty, KlaverjasRules, PilottaRules, SchieberRules, Variant};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{ApiJson, bearer, blocking, table_id};
use crate::api::Snapshot;
use crate::api::analysis::{AnalysisView, CostlyCardView};
use crate::app::AppState;
use crate::auth::MaybeSession;
use crate::error::AppError;
use crate::mistakes::ANALYSIS_BUDGET;
use crate::tables::registry::LocalOptions;
use crate::tables::{Access, Action, Actor, Hint, Tutorial};
use beelot_table::MistakeStep;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/tables", post(create))
        .route("/api/tutorial/tables", post(create_tutorial))
        .route("/api/tables/join", post(join))
        .route("/api/tables/watch", post(watch))
        .route("/api/matchmaking/quick-match", post(quick_match))
        .route("/api/tables/{id}", get(table))
        .route("/api/tables/{id}/actions", post(act))
        .route("/api/tables/{id}/stream-ticket", post(stream_ticket))
        .route("/api/tables/{id}/hint", get(hint))
        .route("/api/tables/{id}/analysis", get(analysis))
        .route("/api/tables/{id}/explanations", get(explanations))
        .route("/api/tables/{id}/mistakes", get(mistakes))
        .route("/api/tables/{id}/debug-file", get(debug_file))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Kind {
    Local,
    Private,
}

/// `seats`, for pass-and-play only: the four seat names from North, empty or null for a bot.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateRequest {
    kind: Kind,
    /// The `/play/now` link's source (US-283), sent only by a direct deal: it counts the deal per source (US-286).
    source: Option<String>,
    variant: Option<Variant>,
    difficulty: Option<Difficulty>,
    announcements: Option<bool>,
    /// Whether Contrée bids may name tout-atout and sans-atout; on when absent.
    all_trumps: Option<bool>,
    /// The Klaverjas rule set (US-214); Amsterdams when absent.
    klaverjas_rules: Option<KlaverjasRules>,
    /// The Pilotta rule set (US-217); Pilotta when absent.
    pilotta_rules: Option<PilottaRules>,
    /// The Schieber rule set (US-220); multipliers on when absent.
    schieber_rules: Option<SchieberRules>,
    /// How many play a Differenzler table, three or four (US-222); four when absent.
    differenzler_players: Option<i64>,
    /// The Classic rule options (US-225); the classic rules when absent.
    classic_rules: Option<ClassicRules>,
    target: Option<i32>,
    seats: Option<Vec<Option<String>>>,
    #[serde(default)]
    player_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JoinRequest {
    #[serde(default)]
    code: String,
    #[serde(default)]
    player_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuickMatchRequest {
    variant: Option<Variant>,
    #[serde(default)]
    player_name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccessResponse {
    table_id: Uuid,
    player_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
}

fn created(access: Access) -> impl IntoResponse {
    (
        StatusCode::CREATED,
        Json(AccessResponse {
            table_id: access.table_id,
            player_token: access.player_token,
            code: access.code,
        }),
    )
}

async fn create(
    State(state): State<AppState>,
    session: MaybeSession,
    ApiJson(request): ApiJson<CreateRequest>,
) -> Result<impl IntoResponse, AppError> {
    let variant = request.variant.unwrap_or(Variant::Classic);
    let account = session.account();
    let registry = &state.registry;
    let schieber_rules = request.schieber_rules.unwrap_or_default();
    let differenzler_players = match request.differenzler_players {
        None | Some(4) => 4,
        Some(3) => 3,
        Some(_) => return Err(AppError::BadRequest),
    };
    let access = match request.kind {
        Kind::Local => registry.create_local(
            variant,
            request.difficulty.unwrap_or(Difficulty::Relaxed),
            LocalOptions {
                announcements: request.announcements.unwrap_or(true),
                all_trumps: request.all_trumps.unwrap_or(true),
                target: request
                    .target
                    .unwrap_or_else(|| default_target_for(variant, schieber_rules)),
                klaverjas_rules: request.klaverjas_rules.unwrap_or_default(),
                pilotta_rules: request.pilotta_rules.unwrap_or_default(),
                schieber_rules,
                differenzler_players,
                classic_rules: request.classic_rules.unwrap_or_default(),
            },
            request.seats,
            account,
        ),
        Kind::Private => registry.create_private(&request.player_name, variant, account),
    }?;
    if let Some(source) = request.source.as_deref() {
        state.measurement.record_deal(source, access.table_id);
    }
    Ok(created(access))
}

/// The lesson to open, or none for the free game (US-199).
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TutorialRequest {
    lesson: Option<String>,
}

async fn create_tutorial(
    State(state): State<AppState>,
    ApiJson(request): ApiJson<TutorialRequest>,
) -> Result<impl IntoResponse, AppError> {
    let tutorial = match request.lesson {
        Some(id) if beelot_table::tutorial::bidding_lesson(&id).is_some() => {
            Tutorial::Bidding { id }
        }
        Some(id) => Tutorial::Lesson { id },
        None => Tutorial::Free,
    };
    Ok(created(state.registry.create_tutorial(tutorial)?))
}

async fn join(
    State(state): State<AppState>,
    session: MaybeSession,
    ApiJson(request): ApiJson<JoinRequest>,
) -> Result<impl IntoResponse, AppError> {
    let account = session.account();
    let access = state
        .registry
        .join(&request.code, &request.player_name, account)
        .await?;
    Ok(created(access))
}

#[derive(Debug, Deserialize)]
struct WatchRequest {
    code: String,
}

/// Opens a table to watch with its invitation code (US-071): a token that reads and never acts.
async fn watch(
    State(state): State<AppState>,
    ApiJson(request): ApiJson<WatchRequest>,
) -> Result<impl IntoResponse, AppError> {
    let access = state.registry.watch(&request.code)?;
    Ok(created(access))
}

async fn quick_match(
    State(state): State<AppState>,
    session: MaybeSession,
    ApiJson(request): ApiJson<QuickMatchRequest>,
) -> Result<impl IntoResponse, AppError> {
    let account = session.account();
    let variant = request.variant.unwrap_or(Variant::Classic);
    // A repeated leaver waits before another public table, and is told how long (US-231).
    if let Some(account) = account
        && let Some(wait) = crate::history::leavers::wait_of(
            &state.pool,
            account,
            state.clock.now(),
            &state.config.limits,
        )
        .await?
    {
        return Err(AppError::conflict(
            "leaver-wait",
            beelot_table::messages::leaver_wait(wait.as_secs().div_ceil(60)),
        ));
    }
    // Quick matches wait for each other, and a fourth player's join may start a match with bots.
    let access = state
        .registry
        .quick_match(&request.player_name, variant, account)
        .await?;
    Ok(created(access))
}

async fn table(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Snapshot>, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let (handle, actor) = state.registry.authorize(id, &token)?;
    Ok(Json(handle.snapshot(actor, state.clock.now())?))
}

/// A single-use ticket, good for 30 seconds, that opens the table's event stream from a URL, so the player token is
/// never in one (`EventSource` cannot send a header).
async fn stream_ticket(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let ticket = state.registry.stream_ticket(id, &token)?;
    Ok(Json(serde_json::json!({ "ticket": ticket })))
}

/// Applies one action and answers the table as the player now sees it, off the async threads: the bots may search
/// before answering.
async fn act(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    ApiJson(action): ApiJson<Action>,
) -> Result<Json<Snapshot>, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let (handle, actor) = state.registry.authorize(id, &token)?;
    let plays_a_card = matches!(action, Action::Card { .. });
    let (outcome, view) = state.registry.act(&handle, actor, action).await?;
    if plays_a_card {
        // Only a signed-in or guest player's own action reaches here, so a card played through it is a human's (US-286).
        state.measurement.record_first_card(id);
    }
    state.hand_over([outcome]);
    Ok(Json(view))
}

/// What the Challenging bot would do in the player's place (US-065). Searching takes a while, off the async threads.
async fn hint(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Hint>, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let (handle, _) = state.registry.authorize(id, &token)?;
    // The view is read at once; the search is the part that takes a while, off the async threads.
    let input = handle.published().hint_input()?;
    let _solving = state.solvers.enter()?;
    Ok(Json(blocking(move || input.solve()).await?))
}

/// The cards of the finished round that cost the player's team ten points or more, found by the solver (US-067).
/// Solving runs off the async threads and never holds the table, so the next round is never held up.
async fn analysis(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Arc<AnalysisView>>, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let (handle, _) = state.registry.authorize(id, &token)?;
    let published = handle.published();
    let input = published.review_input()?;
    // A finished round does not change: while the table's version is the same, the first answer is still the answer.
    if let Some(known) = handle.known_analysis(published.version) {
        return Ok(Json(known));
    }
    let _solving = state.solvers.enter()?;
    let found = blocking(move || {
        costly_cards(
            &input.tricks,
            input.trump,
            input.seat,
            ANALYSIS_BUDGET,
            input.direction,
            input.variant,
            input.declarer,
        )
    })
    .await?;
    let view = Arc::new(AnalysisView {
        complete: found.complete,
        costly: found
            .costly
            .into_iter()
            .map(|card| CostlyCardView {
                trick: card.trick,
                position: card.position,
                played: card.played.into(),
                best: card.best.into(),
                points_lost: card.points_lost,
                reason: card.reason,
            })
            .collect(),
    });
    handle.keep_analysis(published.version, view.clone());
    Ok(Json(view))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExplanationView {
    trick: usize,
    position: usize,
    seat: usize,
    reason: CardReason,
}

/// Why the bots played the cards of the finished round (US-149): the hint engine's reason codes, which the client
/// translates. Cheap, unlike the analysis, so it is answered at once.
async fn explanations(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<ExplanationView>>, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let (handle, _) = state.registry.authorize(id, &token)?;
    let found = handle.published().review_input()?.explanations();
    Ok(Json(
        found
            .into_iter()
            .map(|found| ExplanationView {
                trick: found.trick,
                position: found.position,
                seat: found.seat,
                reason: found.reason,
            })
            .collect(),
    ))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MistakeView {
    code: Mistake,
    seat: usize,
    /// Where a card was played in the round's tricks; absent for a bid.
    #[serde(skip_serializing_if = "Option::is_none")]
    trick: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position: Option<usize>,
}

/// The mistakes the Relaxed bots made in the finished round (US-240), as they were recorded with the moves: the
/// codes the client translates. Cheap, so it is answered at once.
async fn mistakes(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<MistakeView>>, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let (handle, _) = state.registry.authorize(id, &token)?;
    let found = handle.published().review_input()?.mistakes;
    Ok(Json(
        found
            .into_iter()
            .map(|found| {
                let (trick, position) = match found.step {
                    MistakeStep::Bid => (None, None),
                    MistakeStep::Card { trick, position } => (Some(trick), Some(position)),
                };
                MistakeView {
                    code: found.mistake,
                    seat: found.seat,
                    trick,
                    position,
                }
            })
            .collect(),
    ))
}

/// The file name of a table's debug file: the variant and the day, so several files stay apart.
fn debug_file_name(variant: Variant, date: time::Date) -> String {
    let variant = serde_json::to_value(variant)
        .ok()
        .and_then(|value| value.as_str().map(str::to_lowercase))
        .unwrap_or_default()
        .replace('_', "-");
    format!("beelot-game-{variant}-{date}.json")
}

/// Everything about the table, as one file for offline debugging (US-262): its origin and its events, which rebuild it,
/// without the accounts and the names of the other humans. Only a player of the table may ask for it.
async fn debug_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let (handle, actor) = state.registry.authorize(id, &token)?;
    let you = match actor {
        Actor::Seat(seat) => Some(seat),
        Actor::Device => None,
        Actor::Spectator => return Err(AppError::table_unauthorized()),
    };
    let now = state.clock.now();
    let file = handle
        .ask(move |table| beelot_table::DebugFile::of(table, you, now, super::version::VERSION))
        .await?;
    let name = debug_file_name(file.table.variant, now.date());
    let mut response = Json(file).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{name}\""))
            .expect("an ASCII file name"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    Ok(response)
}
