//! Clubs (US-232): a signed-in player creates a private club and shares its code; members see the club, its members and
//! the leaderboard of the matches played between them. Only the owner manages the club, and the owner cannot leave it:
//! deleting the club is how the owner leaves.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ApiJson;
use crate::app::AppState;
use crate::auth::MaybeSession;
use crate::db::clubs::{self, Club};
use crate::error::AppError;
use crate::tables::{messages as msg, required_name};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/clubs", get(list).post(create))
        .route("/api/clubs/join", post(join))
        .route("/api/clubs/{id}", get(show).delete(remove))
        .route("/api/clubs/{id}/leaderboard", get(leaderboard))
        .route("/api/clubs/{id}/leave", post(leave))
        .route("/api/clubs/{id}/members/{account}", delete(remove_member))
}

fn signed_in(session: &MaybeSession) -> Result<Uuid, AppError> {
    session
        .account()
        .ok_or(AppError::sign_in_required(msg::SIGN_IN_FIRST))
}

/// A club id from the path; anything else names no club.
fn club_id(id: &str) -> Result<Uuid, AppError> {
    id.parse().map_err(|_| AppError::NotFound)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClubView {
    id: Uuid,
    name: String,
    code: String,
    owner: Uuid,
}

impl From<Club> for ClubView {
    fn from(club: Club) -> Self {
        ClubView {
            id: club.id,
            name: club.name,
            code: club.code,
            owner: club.owner,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Clubs {
    clubs: Vec<ClubView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MemberView {
    account: Uuid,
    name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClubDetails {
    id: Uuid,
    name: String,
    code: String,
    owner: Uuid,
    members: Vec<MemberView>,
}

/// The clubs the player is a member of.
async fn list(
    State(state): State<AppState>,
    session: MaybeSession,
) -> Result<Json<Clubs>, AppError> {
    let me = signed_in(&session)?;
    let clubs = clubs::of_account(&state.pool, me).await?;
    Ok(Json(Clubs {
        clubs: clubs.into_iter().map(ClubView::from).collect(),
    }))
}

#[derive(Debug, Deserialize)]
struct CreateClub {
    name: String,
}

/// Creates a club with a fresh code; the creator is its owner and first member.
async fn create(
    State(state): State<AppState>,
    session: MaybeSession,
    ApiJson(body): ApiJson<CreateClub>,
) -> Result<Json<ClubView>, AppError> {
    let me = signed_in(&session)?;
    let name = required_name(&body.name)?;
    let code = Uuid::new_v4().simple().to_string();
    let club = clubs::create(&state.pool, me, &name, &code, state.clock.now()).await?;
    Ok(Json(ClubView::from(club)))
}

#[derive(Debug, Deserialize)]
struct JoinClub {
    code: String,
}

/// Joins the club the code names; joining twice changes nothing.
async fn join(
    State(state): State<AppState>,
    session: MaybeSession,
    ApiJson(body): ApiJson<JoinClub>,
) -> Result<Json<ClubView>, AppError> {
    let me = signed_in(&session)?;
    let club = clubs::find_by_code(&state.pool, body.code.trim())
        .await?
        .ok_or_else(|| AppError::conflict("invalid-club-code", msg::INVALID_CODE))?;
    clubs::join(&state.pool, club.id, me, state.clock.now()).await?;
    Ok(Json(ClubView::from(club)))
}

/// The club and its members; only a member sees it.
async fn show(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
) -> Result<Json<ClubDetails>, AppError> {
    let me = signed_in(&session)?;
    let club = member_view(&state, club_id(&id)?, me).await?;
    let members = clubs::members(&state.pool, club.id).await?;
    Ok(Json(ClubDetails {
        id: club.id,
        name: club.name,
        code: club.code,
        owner: club.owner,
        members: members
            .into_iter()
            .map(|member| MemberView {
                account: member.account,
                name: member.name,
            })
            .collect(),
    }))
}

/// Deletes the club; only its owner may.
async fn remove(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let me = signed_in(&session)?;
    let club = clubs::find(&state.pool, club_id(&id)?)
        .await?
        .ok_or(AppError::NotFound)?;
    owner_only(&club, me)?;
    clubs::delete(&state.pool, club.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Leaves the club; the owner cannot leave, deleting the club is how they leave.
async fn leave(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let me = signed_in(&session)?;
    let club = clubs::find(&state.pool, club_id(&id)?)
        .await?
        .ok_or(AppError::NotFound)?;
    if club.owner == me {
        return Err(AppError::Forbidden {
            reason: Some("owner-cannot-leave"),
        });
    }
    if !clubs::leave(&state.pool, club.id, me).await? {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Removes a member; only the owner may.
async fn remove_member(
    State(state): State<AppState>,
    session: MaybeSession,
    Path((id, account)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    let me = signed_in(&session)?;
    let club = clubs::find(&state.pool, club_id(&id)?)
        .await?
        .ok_or(AppError::NotFound)?;
    owner_only(&club, me)?;
    let account = Uuid::parse_str(&account).map_err(|_| AppError::BadRequest)?;
    if !clubs::leave(&state.pool, club.id, account).await? {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct BoardRow {
    rank: i64,
    name: String,
    matches: i64,
    wins: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Leaderboard {
    rows: Vec<BoardRow>,
}

/// The leaderboard of the matches club members played against each other; only a member sees it.
async fn leaderboard(
    State(state): State<AppState>,
    session: MaybeSession,
    Path(id): Path<String>,
) -> Result<Json<Leaderboard>, AppError> {
    let me = signed_in(&session)?;
    let club = member_view(&state, club_id(&id)?, me).await?;
    let board = clubs::leaderboard(&state.pool, club.id).await?;
    let mut rows: Vec<BoardRow> = Vec::with_capacity(board.len());
    for (index, row) in board.iter().enumerate() {
        // Equal wins and matches share a rank.
        let rank = match (
            index.checked_sub(1).map(|previous| &board[previous]),
            rows.last(),
        ) {
            (Some(previous), Some(last))
                if previous.wins == row.wins && previous.matches == row.matches =>
            {
                last.rank
            }
            _ => index as i64 + 1,
        };
        rows.push(BoardRow {
            rank,
            name: row.name.clone(),
            matches: row.matches,
            wins: row.wins,
        });
    }
    Ok(Json(Leaderboard { rows }))
}

/// The club, once the account is known to be a member; a stranger gets the same "not found" as no club at all.
pub(super) async fn member_view(state: &AppState, club: Uuid, me: Uuid) -> Result<Club, AppError> {
    let found = clubs::find(&state.pool, club)
        .await?
        .ok_or(AppError::NotFound)?;
    if !clubs::is_member(&state.pool, found.id, me).await? {
        return Err(AppError::NotFound);
    }
    Ok(found)
}

pub(super) fn owner_only(club: &Club, me: Uuid) -> Result<(), AppError> {
    if club.owner == me {
        Ok(())
    } else {
        Err(AppError::Forbidden {
            reason: Some("not-the-owner"),
        })
    }
}
