//! The installed apps' sign-in routes: `/api/app/…` (ADR-013, US-313 and US-315). An app holds a bearer token, which is
//! the session's own token (`auth::sessions::bearer`), so signing out ends the session on the server as well.

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Json, Redirect, Response};
use axum::routing::{delete, get, post};
use serde::{Deserialize, Serialize};

use crate::app::AppState;
use crate::auth::{MaybeSession, cookies, native, sessions};
use crate::error::AppError;
use crate::limits::ClientIp;
use crate::privacy::events::{EventType, Outcome};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/app/authorize", get(authorize))
        .route("/api/app/token", post(token))
        .route("/api/app/session", delete(sign_out))
}

#[derive(Deserialize)]
struct Authorize {
    redirect_uri: String,
    state: String,
    code_challenge: String,
    code_challenge_method: String,
}

/// Starts an app's browser sign-in. A browser already signed in gets its code at once; any other browser is sent to
/// the home page, which says that the sign-in is for the app, with a cookie that names the request. A bad request is refused, and
/// never says why.
async fn authorize(
    State(state): State<AppState>,
    session: MaybeSession,
    Query(query): Query<Authorize>,
) -> Result<Response, AppError> {
    let valid = native::loopback_redirect(&query.redirect_uri).is_some()
        && query.code_challenge_method == "S256"
        && native::valid_challenge(&query.code_challenge)
        && !query.state.is_empty()
        && query.state.len() <= 256;
    if !valid {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    let request = native::AppRequest::new(&query.code_challenge, &query.redirect_uri, &query.state);
    if let Some(account) = session.account() {
        let Some(url) = state.handoffs.complete(account, &request) else {
            return Err(AppError::CapacityExceeded);
        };
        return Ok(Redirect::to(&url).into_response());
    }
    let Some(id) = state.handoffs.keep_request(request) else {
        return Err(AppError::CapacityExceeded);
    };
    // The home page says that this sign-in is for the app (`app-sign-in`, see `SignInPanel`).
    let mut response = Redirect::to("/?app-sign-in").into_response();
    cookies::append(
        response.headers_mut(),
        [cookies::app_request(&id, state.secure_cookies())],
    );
    Ok(response)
}

#[derive(Deserialize)]
struct Exchange {
    code: String,
    verifier: String,
    redirect_uri: String,
}

#[derive(Serialize)]
struct Issued {
    token: String,
}

/// Exchanges a hand-off code and its PKCE verifier for a bearer token. A refusal never says why.
async fn token(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    body: Bytes,
) -> Result<Response, AppError> {
    let refused = || StatusCode::BAD_REQUEST.into_response();
    let Ok(exchange) = serde_json::from_slice::<Exchange>(&body) else {
        return Ok(refused());
    };
    if native::loopback_redirect(&exchange.redirect_uri).is_none() {
        return Ok(refused());
    }
    let Some(account) =
        state
            .handoffs
            .redeem(&exchange.code, &exchange.verifier, &exchange.redirect_uri)
    else {
        state
            .events
            .record(EventType::SignIn, Outcome::Failure, None, Some(ip))
            .await;
        return Ok(refused());
    };
    let now = state.clock.now();
    let token = sessions::start(&state.pool, account, now).await?;
    state
        .events
        .record(EventType::SignIn, Outcome::Success, Some(account), Some(ip))
        .await;
    Ok(Json(Issued { token }).into_response())
}

/// Ends the bearer session on the server. Only a bearer request can end itself this way; a cookie session signs out
/// through the browser's own route.
async fn sign_out(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    MaybeSession(session): MaybeSession,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let Some(session) = session else {
        return Ok(StatusCode::UNAUTHORIZED.into_response());
    };
    if sessions::bearer(&headers).is_none() {
        return Ok(StatusCode::UNAUTHORIZED.into_response());
    }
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
    Ok(StatusCode::NO_CONTENT.into_response())
}
