//! Shared hands (US-234): a finished round shared by a link, replayed without an account, and the "what if" of one of its
//! cards. The answers hold the hand's cards, the trump, the declarer's seat and the points, and nothing about the players.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use beelot_game::bot::replay::{HandRecord, ReplayError};
use beelot_game::bot::strategies::for_tables;
use beelot_game::{Card, Variant};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use time::Duration;

use super::{ApiJson, bearer, blocking, table_id};
use crate::app::AppState;
use crate::db::shared_hands;
use crate::error::AppError;
use beelot_table::messages as msg;

/// How long a link opens its hand.
pub const SHARED_HAND_RETENTION: Duration = Duration::days(90);
/// 128 random bits in URL-safe base64.
const TOKEN_LENGTH: usize = 22;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/tables/{id}/share-hand", post(share))
        .route("/api/hands/{token}", get(show))
        .route("/api/hands/{token}/what-if", post(what_if))
}

fn new_token() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("the operating system's random generator");
    URL_SAFE_NO_PAD.encode(bytes)
}

fn hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Answers of a hand are never kept by a cache nor listed by a search engine.
pub(super) fn private(response: impl IntoResponse) -> Response {
    let mut response = response.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    response
}

/// The record a link opens; whatever is wrong with the link, the answer is the same `404`.
async fn record_of(state: &AppState, token: &str) -> Result<HandRecord, AppError> {
    if token.len() != TOKEN_LENGTH
        || !token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(AppError::NotFound);
    }
    shared_hands::find(&state.pool, &hash(token), state.clock.now())
        .await?
        .ok_or(AppError::NotFound)
}

fn refusal(error: ReplayError) -> AppError {
    match error {
        ReplayError::NoSuchCard => AppError::NotFound,
        ReplayError::IllegalCard => AppError::conflict("illegal-card", msg::ILLEGAL_CARD),
        ReplayError::Unsupported | ReplayError::Invalid => {
            AppError::conflict("no-review", msg::NO_REVIEW)
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Shared {
    token: String,
    path: String,
}

/// Shares the table's finished round: a player of the table, once the round is over.
async fn share(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let token = bearer(&headers)
        .ok_or_else(AppError::table_unauthorized)?
        .to_owned();
    let id = table_id(&id)?;
    let (handle, _) = state.registry.authorize(id, &token)?;
    let record = handle.published().hand_record()?;
    record.validate().map_err(refusal)?;
    let link = new_token();
    let now = state.clock.now();
    shared_hands::insert(
        &state.pool,
        &hash(&link),
        &record,
        now,
        now + SHARED_HAND_RETENTION,
    )
    .await?;
    let path = format!("/hand/{link}");
    Ok(private(Json(Shared { token: link, path })))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HandView {
    variant: Variant,
    trump: beelot_game::Trump,
    declarer: usize,
    tricks: Vec<beelot_game::bot::replay::ReplayedTrick>,
    points: beelot_game::bot::replay::CardPoints,
}

async fn show(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Response, AppError> {
    let record = record_of(&state, &token).await?;
    let (tricks, points) = record.replay().map_err(refusal)?;
    Ok(private(Json(HandView {
        variant: record.variant,
        trump: record.trump,
        declarer: record.declarer,
        tricks,
        points,
    })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WhatIfRequest {
    trick: usize,
    position: usize,
    card: Card,
}

/// The bots play on from another card. The search runs off the async threads, inside the solver gate.
async fn what_if(
    State(state): State<AppState>,
    Path(token): Path<String>,
    ApiJson(request): ApiJson<WhatIfRequest>,
) -> Result<Response, AppError> {
    let record = record_of(&state, &token).await?;
    answer_what_if(&state, record, request).await
}

/// The bots play on from another card of a finished round's record.
pub(super) async fn answer_what_if(
    state: &AppState,
    record: HandRecord,
    request: WhatIfRequest,
) -> Result<Response, AppError> {
    let _solving = state.solvers.enter()?;
    let answer = blocking(move || {
        record.what_if(request.trick, request.position, request.card, for_tables())
    })
    .await?
    .map_err(refusal)?;
    Ok(private(Json(answer)))
}
