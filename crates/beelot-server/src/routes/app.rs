//! The installed apps' sign-in routes: `/api/app/…` (ADR-013, US-313 and US-315). An app holds a bearer token, which is
//! the session's own token (`auth::sessions::bearer`), so signing out ends the session on the server as well.

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Json, Redirect, Response};
use axum::routing::{delete, get, post};
use serde::{Deserialize, Serialize};
use webauthn_rs::prelude::{Passkey, PublicKeyCredential};

use crate::app::AppState;
use crate::auth::{MaybeSession, cookies, native, sessions};
use crate::db::{device_links, passkeys};
use crate::error::AppError;
use crate::limits::ClientIp;
use crate::privacy::events::{EventType, Outcome};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/app/authorize", get(authorize))
        .route("/api/app/token", post(token))
        .route("/api/app/session", delete(sign_out))
        .route("/api/link/start", post(link_start))
        .route("/api/link/approve/options", post(link_approve_options))
        .route("/api/link/approve", post(link_approve))
        .route("/api/link/collect", post(link_collect))
}

#[derive(Deserialize)]
struct Authorize {
    redirect_uri: String,
    state: String,
    code_challenge: String,
    code_challenge_method: String,
}

/// Starts an app's browser sign-in. Every browser goes to the home page, which says that the sign-in is for the app, with
/// a cookie that names the request; the code is sent only after the player's passkey sign-in on that page, so a program
/// on the computer that opens this address gets nothing without the player's passkey (RFC 8252, 8.6). A bad request is
/// refused, and never says why.
async fn authorize(
    State(state): State<AppState>,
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

// Device link (US-314): a new device shows a code, a signed-in device approves it with its passkey, and the new device
// collects its token once. Only hashes are stored: the code's and the new device's secret's.

#[derive(Serialize)]
struct Started {
    code: String,
    secret: String,
}

#[derive(Deserialize)]
struct CodeBody {
    code: String,
}

/// A new device asks for a code and keeps its secret, which only it knows.
async fn link_start(State(state): State<AppState>) -> Result<Response, AppError> {
    let code = native::link_code();
    let secret = sessions::new_token();
    let now = state.clock.now();
    let expires = now + time::Duration::try_from(native::LINK_KEPT_FOR).expect("five minutes");
    device_links::insert(
        &state.pool,
        &sessions::hash(&native::canonical_link_code(&code).expect("a generated code")),
        &sessions::hash(&secret),
        now,
        expires,
    )
    .await?;
    Ok(Json(Started { code, secret }).into_response())
}

/// The live link of a typed code that no account has approved yet.
async fn open_link(state: &AppState, typed: &str) -> Result<Option<[u8; 32]>, AppError> {
    let Some(canonical) = native::canonical_link_code(typed) else {
        return Ok(None);
    };
    let hash = sessions::hash(&canonical);
    let Some(link) = device_links::find_by_code(&state.pool, &hash).await? else {
        return Ok(None);
    };
    let live = link.expires_at > state.clock.now() && link.account_id.is_none();
    Ok(live.then_some(hash))
}

/// The passkey options for approving a link: the approving device's own passkey must answer them.
async fn link_approve_options(
    State(state): State<AppState>,
    session: MaybeSession,
    Json(body): Json<CodeBody>,
) -> Result<Response, AppError> {
    if session.account().is_none() {
        return Ok(StatusCode::UNAUTHORIZED.into_response());
    }
    if open_link(&state, &body.code).await?.is_none() {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }
    let (ceremony, options) = state.passkeys.sign_in_options()?;
    Ok(Json(serde_json::json!({ "ceremony": ceremony, "options": options })).into_response())
}

#[derive(Deserialize)]
struct Approval {
    code: String,
    ceremony: String,
    assertion: PublicKeyCredential,
}

/// Approves a link with the signed-in device's own passkey: the passkey must belong to the signed-in account.
async fn link_approve(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    session: MaybeSession,
    body: Bytes,
) -> Result<Response, AppError> {
    let Some(account) = session.account() else {
        return Ok(StatusCode::UNAUTHORIZED.into_response());
    };
    let refused = || StatusCode::BAD_REQUEST.into_response();
    let Ok(approval) = serde_json::from_slice::<Approval>(&body) else {
        return Ok(refused());
    };
    let ceremony = state.passkeys.take(&approval.ceremony);
    let Some((asserted, credential_id)) = state.passkeys.identify(&approval.assertion) else {
        return Ok(refused());
    };
    let Some(hash) = open_link(&state, &approval.code).await? else {
        return Ok(refused());
    };
    let stored = passkeys::find(&state.pool, asserted, &credential_id).await?;
    let Some(mut passkey) = stored.and_then(|stored| serde_json::from_str::<Passkey>(&stored).ok())
    else {
        return Ok(refused());
    };
    let Some(result) = state
        .passkeys
        .finish_sign_in(ceremony, &approval.assertion, &passkey)
    else {
        state
            .events
            .record(EventType::SignIn, Outcome::Failure, Some(account), Some(ip))
            .await;
        return Ok(refused());
    };
    if asserted != account {
        return Ok(refused());
    }
    let now = state.clock.now();
    passkey.update_credential(&result);
    let updated = serde_json::to_string(&passkey).map_err(anyhow::Error::from)?;
    passkeys::update(&state.pool, account, &updated, now).await?;
    if !device_links::approve(&state.pool, &hash, account).await? {
        return Ok(refused());
    }
    state
        .events
        .record(EventType::SignIn, Outcome::Success, Some(account), Some(ip))
        .await;
    Ok(StatusCode::NO_CONTENT.into_response())
}

#[derive(Deserialize)]
struct Collect {
    secret: String,
}

/// The new device collects its token once its link is approved: 202 while it waits, 410 when the link is unknown,
/// expired or already collected.
async fn link_collect(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    body: Bytes,
) -> Result<Response, AppError> {
    let gone = || StatusCode::GONE.into_response();
    let Ok(collect) = serde_json::from_slice::<Collect>(&body) else {
        return Ok(gone());
    };
    let secret_hash = sessions::hash(&collect.secret);
    let Some(link) = device_links::find_by_secret(&state.pool, &secret_hash).await? else {
        return Ok(gone());
    };
    if link.expires_at <= state.clock.now() {
        device_links::delete(&state.pool, &secret_hash).await?;
        return Ok(gone());
    }
    let Some(account) = link.account_id else {
        return Ok(StatusCode::ACCEPTED.into_response());
    };
    if !device_links::delete(&state.pool, &secret_hash).await? {
        return Ok(gone());
    }
    let token = sessions::start(&state.pool, account, state.clock.now()).await?;
    state
        .events
        .record(EventType::SignIn, Outcome::Success, Some(account), Some(ip))
        .await;
    Ok(Json(Issued { token }).into_response())
}
