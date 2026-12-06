//! `GET /api/account`, `PUT /api/account/name`, `PUT /api/account/look` and `POST /api/sign-out`.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::app::AppState;
use crate::auth::{MaybeSession, cookies, sessions};
use crate::db::accounts::{self, CARD_FACES};
use crate::error::AppError;
use crate::limits::ClientIp;
use crate::privacy::events::{EventType, Outcome};
use crate::routes::ApiJson;
use crate::tables::messages as msg;
use crate::tables::seats::{known_avatar, required_name};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/account", get(account))
        .route("/api/account/name", put(rename))
        .route("/api/account/look", put(set_look))
        .route("/api/sign-out", post(sign_out))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountView {
    signed_in: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "time::serde::rfc3339::option"
    )]
    last_sign_in_at: Option<OffsetDateTime>,
    /// The avatar and the card faces the account chose (US-235).
    #[serde(skip_serializing_if = "Option::is_none")]
    avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    card_faces: Option<String>,
}

const GUEST: AccountView = AccountView {
    signed_in: false,
    name: None,
    last_sign_in_at: None,
    avatar: None,
    card_faces: None,
};

/// The account of the request. It also renews the session cookie the browser holds (a cookie from before cookies had a
/// lifetime included), so a signed-in player who opens the page keeps the sign-in across restarts.
async fn account(
    State(state): State<AppState>,
    session: MaybeSession,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let Some(session) = session.0 else {
        return Ok(Json(GUEST).into_response());
    };
    let Some(account) = accounts::find(&state.pool, session.account_id).await? else {
        // The account is gone, deleted while this session was away: the session goes with it.
        sessions::end(&state.pool, &session.token_hash).await?;
        return Ok(Json(GUEST).into_response());
    };
    let mut response = Json(AccountView {
        signed_in: true,
        // Beelot keeps one sign-in date, the last one (US-129), and shows it.
        name: Some(account.display_name),
        last_sign_in_at: Some(account.last_sign_in_at),
        avatar: account.avatar,
        card_faces: account.card_faces,
    })
    .into_response();
    if let Some(token) = sessions::token(&headers) {
        let max_age = sessions::cookie_max_age(session.signed_in_at, state.clock.now());
        cookies::append(
            response.headers_mut(),
            cookies::session(token, state.secure_cookies(), max_age),
        );
    }
    Ok(response)
}

/// Ends the session, records the sign-out, takes the cookie away and gives a new CSRF token.
async fn sign_out(
    State(state): State<AppState>,
    session: MaybeSession,
    ClientIp(ip): ClientIp,
) -> Result<Response, AppError> {
    if let Some(session) = session.0 {
        sessions::end(&state.pool, &session.token_hash).await?;
        state
            .events
            .record(
                EventType::SignOut,
                Outcome::Success,
                Some(session.account_id),
                Some(ip),
            )
            .await;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    let secure = state.secure_cookies();
    let headers = response.headers_mut();
    cookies::append(headers, cookies::session_cleared(secure));
    cookies::append(headers, cookies::csrf(&cookies::new_csrf_token(), secure));
    Ok(response)
}

#[derive(Debug, Serialize, Deserialize)]
struct DisplayName {
    name: String,
}

/// Changes the name other players see, under the rules of any player name: required, at most 30 characters. Tables
/// joined afterwards, the match history and the leaderboard use it; a seat already taken keeps the name it was given.
async fn rename(
    State(state): State<AppState>,
    session: MaybeSession,
    ApiJson(body): ApiJson<DisplayName>,
) -> Result<Json<DisplayName>, AppError> {
    let account = session.account().ok_or(AppError::Unauthorized {
        code: "sign-in-required",
        message: msg::SIGN_IN_NAME,
    })?;
    let name = required_name(&body.name)?;
    accounts::rename(&state.pool, account, &name).await?;
    Ok(Json(DisplayName { name }))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Look {
    avatar: Option<String>,
    card_faces: Option<String>,
}

/// Keeps the avatar and the card faces of the account (US-235), so they follow the player to another device. A name the
/// page does not know is refused; null takes the choice back to the default.
async fn set_look(
    State(state): State<AppState>,
    session: MaybeSession,
    ApiJson(body): ApiJson<Look>,
) -> Result<Json<Look>, AppError> {
    let account = session.account().ok_or(AppError::Unauthorized {
        code: "sign-in-required",
        message: msg::SIGN_IN_NAME,
    })?;
    let avatar = match body.avatar.as_deref() {
        None => None,
        Some(name) => Some(known_avatar(name).ok_or(AppError::BadRequest)?),
    };
    let card_faces = match body.card_faces.as_deref() {
        None => None,
        Some(name) => Some(
            CARD_FACES
                .into_iter()
                .find(|faces| *faces == name)
                .ok_or(AppError::BadRequest)?,
        ),
    };
    accounts::set_look(&state.pool, account, avatar, card_faces).await?;
    Ok(Json(Look {
        avatar: avatar.map(str::to_owned),
        card_faces: card_faces.map(str::to_owned),
    }))
}
