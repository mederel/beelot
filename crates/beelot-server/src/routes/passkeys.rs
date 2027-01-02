//! Signing up and signing in with a passkey: `/api/passkeys/…`. A refusal never says why; it records a failure.

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::post;
use uuid::Uuid;
use webauthn_rs::prelude::{Passkey, PublicKeyCredential, RegisterPublicKeyCredential};

use crate::app::AppState;
use crate::auth::passkeys::Ceremony;
use crate::auth::{cookies, pseudonyms, sessions};
use crate::db::{accounts, passkeys};
use crate::error::AppError;
use crate::limits::ClientIp;
use crate::privacy::events::{EventType, Outcome};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/passkeys/sign-up/options", post(sign_up_options))
        .route("/api/passkeys/sign-up", post(sign_up))
        .route("/api/passkeys/sign-in/options", post(sign_in_options))
        .route("/api/passkeys/sign-in", post(sign_in))
}

fn ceremony_taken(headers: &HeaderMap, state: &AppState) -> Option<Ceremony> {
    cookies::value(headers, cookies::CEREMONY).and_then(|id| state.passkeys.take(id))
}

/// Starting a ceremony counts against the address's hourly limit; finishing one never does.
async fn limited(state: &AppState, ip: std::net::IpAddr) -> Option<Response> {
    if state
        .passkeys
        .limiter
        .try_acquire(&crate::limits::limit_key(ip))
    {
        return None;
    }
    state
        .events
        .record(EventType::RateLimited, Outcome::Refused, None, Some(ip))
        .await;
    let mut refused = StatusCode::TOO_MANY_REQUESTS.into_response();
    refused
        .headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from_static("3600"));
    Some(refused)
}

/// The options to answer, with the cookie that names the ceremony.
fn options(id: &str, secure: bool, body: impl serde::Serialize) -> Response {
    let mut response = Json(body).into_response();
    cookies::append(response.headers_mut(), [cookies::ceremony(id, secure)]);
    response
}

/// The form's `language`, else `Accept-Language`, names the pseudonym's language.
async fn sign_up_options(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    if let Some(refused) = limited(&state, ip).await {
        return Ok(refused);
    }
    let form_language = url::form_urlencoded::parse(&body)
        .find(|(key, _)| key == "language")
        .map(|(_, value)| value.into_owned());
    let accept = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok());
    let language = pseudonyms::language(form_language.as_deref(), accept);
    let (id, challenge) = state.passkeys.sign_up_options(language)?;
    Ok(options(&id, state.secure_cookies(), challenge))
}

async fn sign_in_options(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
) -> Result<Response, AppError> {
    if let Some(refused) = limited(&state, ip).await {
        return Ok(refused);
    }
    let (id, challenge) = state.passkeys.sign_in_options()?;
    Ok(options(&id, state.secure_cookies(), challenge))
}

/// Starts the session of a player who has just signed up or in: a new session and a new CSRF token.
async fn signed_in(
    state: &AppState,
    account: Uuid,
    ip: std::net::IpAddr,
) -> Result<Response, AppError> {
    let now = state.clock.now();
    let token = sessions::start(&state.pool, account, now).await?;
    state
        .events
        .record(EventType::SignIn, Outcome::Success, Some(account), Some(ip))
        .await;
    let mut response = StatusCode::NO_CONTENT.into_response();
    let secure = state.secure_cookies();
    let headers = response.headers_mut();
    cookies::append(
        headers,
        cookies::session(&token, secure, sessions::cookie_max_age(now, now)),
    );
    cookies::append(headers, cookies::csrf(&cookies::new_csrf_token(), secure));
    cookies::append(headers, [cookies::ceremony_cleared(secure)]);
    Ok(response)
}

async fn refused(
    state: &AppState,
    r#type: EventType,
    status: StatusCode,
    ip: std::net::IpAddr,
) -> Response {
    state
        .events
        .record(r#type, Outcome::Failure, None, Some(ip))
        .await;
    status.into_response()
}

/// Verifies the new passkey and stores it with its account, both or neither, then signs the browser in.
async fn sign_up(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let ceremony = ceremony_taken(&headers, &state);
    let credential = serde_json::from_slice::<RegisterPublicKeyCredential>(&body).ok();
    let made =
        credential.and_then(|credential| state.passkeys.finish_sign_up(ceremony, &credential));
    let Some((account, name, passkey)) = made else {
        return Ok(refused(&state, EventType::SignUp, StatusCode::BAD_REQUEST, ip).await);
    };
    let now = state.clock.now();
    let stored = serde_json::to_string(&passkey).map_err(anyhow::Error::from)?;
    let mut transaction = state.pool.begin().await?;
    accounts::insert(
        &mut *transaction,
        &accounts::Account::new(account, name, now),
    )
    .await?;
    if let Err(error) =
        passkeys::insert(&mut *transaction, account, passkey.cred_id(), &stored, now).await
    {
        // Only a credential id another account already holds is the player's key to change: any other failure is the
        // server's, answered 500 and logged, with no `SIGN_UP` failure recorded; the dropped transaction rolls back.
        if !passkeys::credential_taken(&error) {
            return Err(error.into());
        }
        transaction.rollback().await?;
        return Ok(refused(&state, EventType::SignUp, StatusCode::BAD_REQUEST, ip).await);
    }
    transaction.commit().await?;
    state
        .events
        .record(EventType::SignUp, Outcome::Success, Some(account), Some(ip))
        .await;
    signed_in(&state, account, ip).await
}

/// Verifies the assertion with the account's passkey, stores its new counter, and signs the browser in.
async fn sign_in(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let ceremony = ceremony_taken(&headers, &state);
    let failed = || refused(&state, EventType::SignIn, StatusCode::UNAUTHORIZED, ip);
    let Ok(assertion) = serde_json::from_slice::<PublicKeyCredential>(&body) else {
        return Ok(failed().await);
    };
    let Some((account, credential_id)) = state.passkeys.identify(&assertion) else {
        return Ok(failed().await);
    };
    let Some(stored) = passkeys::find(&state.pool, account, &credential_id).await? else {
        return Ok(failed().await);
    };
    let Ok(mut passkey) = serde_json::from_str::<Passkey>(&stored) else {
        return Ok(failed().await);
    };
    let Some(result) = state
        .passkeys
        .finish_sign_in(ceremony, &assertion, &passkey)
    else {
        return Ok(failed().await);
    };
    let now = state.clock.now();
    passkey.update_credential(&result);
    let updated = serde_json::to_string(&passkey).map_err(anyhow::Error::from)?;
    passkeys::update(&state.pool, account, &updated, now).await?;
    accounts::record_sign_in(&state.pool, account, now).await?;
    // A sign-in an installed app started (ADR-013) answers with the app's loopback address instead of starting a browser
    // session; the app then exchanges the code for its own token. Without that cookie the answer is the same as ever.
    let app_request = cookies::value(&headers, cookies::APP_REQUEST)
        .and_then(|id| state.handoffs.take_request(id));
    if let Some(request) = app_request {
        let Some(url) = state.handoffs.complete(account, &request) else {
            return Err(AppError::CapacityExceeded);
        };
        let secure = state.secure_cookies();
        let mut response = Json(AppRedirect { redirect: url }).into_response();
        cookies::append(
            response.headers_mut(),
            [
                cookies::app_request_cleared(secure),
                cookies::ceremony_cleared(secure),
            ],
        );
        return Ok(response);
    }
    signed_in(&state, account, ip).await
}

/// The loopback address an app's browser sign-in continues at.
#[derive(serde::Serialize)]
struct AppRedirect {
    redirect: String,
}
