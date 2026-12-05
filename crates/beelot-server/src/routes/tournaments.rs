//! Tournaments of a club (US-232): the owner schedules a bracket of pairs, members register with a partner, the bracket
//! starts at its time (or when the owner says), and each match is an ordinary private table whose result the history
//! brings back (`db::tournaments::apply_finished`). Like the clubs, only the members of the club see a tournament.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

use super::ApiJson;
use super::clubs::{member_view, owner_only};
use crate::app::AppState;
use crate::auth::MaybeSession;
use crate::db::clubs;
use crate::db::tournaments::{self, Decided, Registered, Started, Status, Tournament};
use crate::error::AppError;
use crate::tables::{messages as msg, required_name};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/clubs/{id}/tournaments", get(list).post(create))
        .route("/api/tournaments/{id}", get(show))
        .route(
            "/api/tournaments/{id}/register",
            post(register).delete(withdraw),
        )
        .route("/api/tournaments/{id}/start", post(start))
        .route(
            "/api/tournaments/{id}/matches/{round}/{slot}/result",
            post(result),
        )
}

fn signed_in(session: &MaybeSession) -> Result<Uuid, AppError> {
    session
        .account()
        .ok_or(AppError::sign_in_required(msg::SIGN_IN_FIRST))
}

/// An id from the path; anything else names nothing.
fn parse_id(id: &str) -> Result<Uuid, AppError> {
    id.parse().map_err(|_| AppError::NotFound)
}

/// A refusal that carries its own code; the text is the generic "the request is not valid".
fn refused(code: &'static str) -> AppError {
    AppError::conflict(code, msg::BAD_REQUEST)
}

fn rfc3339(time: OffsetDateTime) -> String {
    time.format(&Rfc3339).unwrap_or_default()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TournamentView {
    id: Uuid,
    club: Uuid,
    name: String,
    starts_at: String,
    status: &'static str,
}

impl From<&Tournament> for TournamentView {
    fn from(tournament: &Tournament) -> Self {
        TournamentView {
            id: tournament.id,
            club: tournament.club,
            name: tournament.name.clone(),
            starts_at: rfc3339(tournament.starts_at),
            status: tournament.status.as_str(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Tournaments {
    tournaments: Vec<TournamentView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PairView {
    captain: Uuid,
    captain_name: String,
    partner: Uuid,
    partner_name: String,
    seed: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MatchView {
    round: u32,
    slot: u32,
    a: Option<u32>,
    b: Option<u32>,
    winner: Option<u32>,
    match_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Details {
    #[serde(flatten)]
    tournament: TournamentView,
    pairs: Vec<PairView>,
    matches: Vec<MatchView>,
    /// The winning pair once the tournament is finished.
    champions: Option<PairView>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateTournament {
    name: String,
    starts_at: String,
}

/// Schedules a tournament; only the club's owner may.
async fn create(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(club): Path<String>,
    ApiJson(body): ApiJson<CreateTournament>,
) -> Result<Json<TournamentView>, AppError> {
    let me = signed_in(&session)?;
    let club = member_view(&state, parse_id(&club)?, me).await?;
    owner_only(&club, me)?;
    let name = required_name(&body.name)?;
    let starts_at =
        OffsetDateTime::parse(body.starts_at.trim(), &Rfc3339).map_err(|_| AppError::BadRequest)?;
    let now = state.clock.now();
    if starts_at <= now {
        return Err(refused("start-in-the-past"));
    }
    let tournament = tournaments::create(&state.pool, club.id, &name, starts_at, now).await?;
    Ok(Json(TournamentView::from(&tournament)))
}

/// The club's tournaments; only a member sees them.
async fn list(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(club): Path<String>,
) -> Result<Json<Tournaments>, AppError> {
    let me = signed_in(&session)?;
    let club = member_view(&state, parse_id(&club)?, me).await?;
    let found = tournaments::of_club(&state.pool, club.id).await?;
    Ok(Json(Tournaments {
        tournaments: found.iter().map(TournamentView::from).collect(),
    }))
}

/// The tournament, once the account is known to be a member of its club: a stranger gets the same "not found" as for no
/// tournament at all.
async fn visible(
    state: &AppState,
    tournament: &str,
    me: Uuid,
) -> Result<(Tournament, clubs::Club), AppError> {
    let tournament = tournaments::find(&state.pool, parse_id(tournament)?)
        .await?
        .ok_or(AppError::NotFound)?;
    let club = member_view(state, tournament.club, me).await?;
    Ok((tournament, club))
}

/// The tournament with its pairs, its bracket and its champions.
async fn show(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
) -> Result<Json<Details>, AppError> {
    let me = signed_in(&session)?;
    let (tournament, _) = visible(&state, &id, me).await?;
    let entries = tournaments::entries(&state.pool, tournament.id).await?;
    let matches = tournaments::matches(&state.pool, tournament.id).await?;
    let pairs: Vec<PairView> = entries
        .into_iter()
        .map(|entry| PairView {
            captain: entry.captain,
            captain_name: entry.captain_name,
            partner: entry.partner,
            partner_name: entry.partner_name,
            seed: entry.seed,
        })
        .collect();
    let champions = tournament.champion_seed.and_then(|champion| {
        pairs
            .iter()
            .find(|pair| pair.seed == Some(champion))
            .cloned()
    });
    Ok(Json(Details {
        tournament: TournamentView::from(&tournament),
        pairs,
        matches: matches
            .into_iter()
            .map(|found| MatchView {
                round: found.round,
                slot: found.slot,
                a: found.a,
                b: found.b,
                winner: found.winner,
                match_id: found.match_id,
            })
            .collect(),
        champions,
    }))
}

#[derive(Debug, Deserialize)]
struct Register {
    partner: Uuid,
}

/// Registers the caller and a partner of the same club as a pair, until the start.
async fn register(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
    ApiJson(body): ApiJson<Register>,
) -> Result<StatusCode, AppError> {
    let me = signed_in(&session)?;
    let (tournament, club) = visible(&state, &id, me).await?;
    if body.partner == me {
        return Err(AppError::BadRequest);
    }
    if !clubs::is_member(&state.pool, club.id, body.partner).await? {
        return Err(refused("partner-not-a-member"));
    }
    let now = state.clock.now();
    if tournament.starts_at <= now {
        return Err(refused("registration-closed"));
    }
    match tournaments::register(&state.pool, tournament.id, me, body.partner, now).await? {
        Registered::Done => Ok(StatusCode::NO_CONTENT),
        Registered::Closed => Err(refused("registration-closed")),
        Registered::Busy => Err(refused("already-registered")),
    }
}

/// Withdraws the caller's pair while registration is open.
async fn withdraw(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let me = signed_in(&session)?;
    let (tournament, _) = visible(&state, &id, me).await?;
    if !tournaments::unregister(&state.pool, tournament.id, me).await? {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Starts the tournament now; only the club's owner may.
async fn start(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let me = signed_in(&session)?;
    let (tournament, club) = visible(&state, &id, me).await?;
    owner_only(&club, me)?;
    match tournaments::start(&state.pool, tournament.id).await? {
        Started::Done => Ok(StatusCode::NO_CONTENT),
        Started::NotOpen => Err(refused("registration-closed")),
        Started::TooFew => Err(refused("not-enough-pairs")),
    }
}

#[derive(Debug, Deserialize)]
struct ResultBody {
    /// The account of the winning pair's captain.
    winner: Uuid,
}

/// Records the winner of a match by the owner's word, for a pair that did not turn up.
async fn result(
    State(state): State<AppState>,
    session: MaybeSession,
    Path((id, round, slot)): Path<(String, u32, u32)>,
    ApiJson(body): ApiJson<ResultBody>,
) -> Result<StatusCode, AppError> {
    let me = signed_in(&session)?;
    let (tournament, club) = visible(&state, &id, me).await?;
    owner_only(&club, me)?;
    if tournament.status != Status::Running {
        return Err(refused("match-not-ready"));
    }
    let entries = tournaments::entries(&state.pool, tournament.id).await?;
    let seed = entries
        .iter()
        .find(|entry| entry.captain == body.winner)
        .and_then(|entry| entry.seed)
        .ok_or(AppError::BadRequest)?;
    match tournaments::set_winner(&state.pool, tournament.id, round, slot, seed).await? {
        Decided::Done => Ok(StatusCode::NO_CONTENT),
        Decided::NoSuchMatch => Err(AppError::NotFound),
        Decided::NotReady => Err(refused("match-not-ready")),
        Decided::AlreadyDecided => Err(refused("match-decided")),
    }
}
