//! The installed apps' browser sign-in (ADR-013, US-313 and US-315), through the router, on MariaDB: the helpers are the
//! passkey tests' (a copy, so that the passkey tests stay as they are).
//!
//! Signing up and signing in with a passkey, through the router, on MariaDB. Ports `PasskeySignUpIntegrationTest`,
//! `PasskeySignInIntegrationTest`, `SignInSuccessHandlerTest`, `AccountServiceTest` and `PasskeyRequestFilterTest`.
//!
//! The software passkey of webauthn-authenticator-rs keeps no resident keys and returns no user handle, so the test
//! plays the browser's part around it: it asks it for a non-resident key, names the credential to sign with, and adds
//! the user handle a discoverable passkey returns. The server's checks are unchanged.

#![allow(dead_code)]

mod common;
#[path = "common/db.rs"]
mod db;

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use beelot_server::app::router;
use beelot_server::clock::FakeClock;
use beelot_server::config::{Config, Limits};
use common::{body_bytes, state_with};
use serde_json::Value;
use sqlx::MySqlPool;
use time::Duration;
use tower::ServiceExt;
use url::Url;
use webauthn_authenticator_rs::WebauthnAuthenticator;
use webauthn_authenticator_rs::softpasskey::SoftPasskey;
use webauthn_rs::prelude::{
    CreationChallengeResponse, PublicKeyCredential, RegisterPublicKeyCredential,
    RequestChallengeResponse,
};
use webauthn_rs_proto::{AllowCredentials, AuthenticatorTransport};

const CSRF: &str = "5f0c9a2e-test-csrf-token";
const ORIGIN: &str = "http://localhost:8080";

struct World {
    app: Router,
    clock: Arc<FakeClock>,
    pool: MySqlPool,
}

/// A browser: its cookies, and its passkey once made.
struct Browser {
    ceremony: Option<String>,
    session: Option<String>,
    app: Option<String>,
    authenticator: SoftPasskey,
    credential: Option<(Vec<u8>, Vec<u8>)>,
}

impl Browser {
    fn new() -> Self {
        Self {
            ceremony: None,
            session: None,
            app: None,
            authenticator: SoftPasskey::new(true),
            credential: None,
        }
    }

    fn cookies(&self) -> String {
        let mut cookies = vec![format!("XSRF-TOKEN={CSRF}")];
        if let Some(ceremony) = &self.ceremony {
            cookies.push(format!("BEELOT_CEREMONY={ceremony}"));
        }
        if let Some(session) = &self.session {
            cookies.push(format!("BEELOT_SESSION={session}"));
        }
        if let Some(app) = &self.app {
            cookies.push(format!("BEELOT_APP={app}"));
        }
        cookies.join("; ")
    }
}

async fn world_with(limits: Limits) -> World {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config {
        limits,
        ..Config::default()
    });
    World {
        app: router(state.with_pool(pool.clone())),
        clock,
        pool,
    }
}

async fn world() -> World {
    world_with(Limits::default()).await
}

fn set_cookie(response: &axum::http::Response<Body>, name: &str) -> Option<String> {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find_map(|cookie| cookie.strip_prefix(&format!("{name}=")).map(str::to_owned))
}

fn cookie_value(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap().to_owned()
}

impl World {
    async fn post(
        &self,
        browser: &mut Browser,
        path: &str,
        content_type: &str,
        body: String,
    ) -> (StatusCode, Vec<u8>, axum::http::HeaderMap) {
        let request = Request::post(path)
            .header(header::COOKIE, browser.cookies())
            .header("X-XSRF-TOKEN", CSRF)
            .header(header::CONTENT_TYPE, content_type)
            .header("x-forwarded-for", "203.0.113.7")
            .body(Body::from(body))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        if let Some(ceremony) = set_cookie(&response, "BEELOT_CEREMONY") {
            browser.ceremony = Some(cookie_value(&ceremony)).filter(|value| !value.is_empty());
        }
        if let Some(session) = set_cookie(&response, "BEELOT_SESSION") {
            browser.session = Some(cookie_value(&session)).filter(|value| !value.is_empty());
        }
        if let Some(app) = set_cookie(&response, "BEELOT_APP") {
            browser.app = Some(cookie_value(&app)).filter(|value| !value.is_empty());
        }
        let status = response.status();
        let headers = response.headers().clone();
        (status, body_bytes(response).await, headers)
    }

    async fn sign_up_options(&self, browser: &mut Browser, language: &str) -> (StatusCode, Value) {
        let (status, body, _) = self
            .post(
                browser,
                "/api/passkeys/sign-up/options",
                "application/x-www-form-urlencoded",
                format!("language={language}"),
            )
            .await;
        (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
    }

    /// The passkey's answer to the options, made as the browser makes it.
    fn register(
        browser: &mut Browser,
        options: &Value,
        origin: &str,
    ) -> RegisterPublicKeyCredential {
        let mut challenge: CreationChallengeResponse =
            serde_json::from_value(options.clone()).unwrap();
        // The software passkey keeps no resident keys.
        if let Some(selection) = challenge.public_key.authenticator_selection.as_mut() {
            selection.require_resident_key = false;
            selection.resident_key = None;
        }
        let user = challenge.public_key.user.id.to_vec();
        let credential = browser
            .authenticator
            .do_registration(Url::parse(origin).unwrap(), challenge)
            .unwrap();
        browser.credential = Some((credential.raw_id.to_vec(), user));
        credential
    }

    async fn finish_sign_up(
        &self,
        browser: &mut Browser,
        credential: &RegisterPublicKeyCredential,
    ) -> StatusCode {
        self.post(
            browser,
            "/api/passkeys/sign-up",
            "application/json",
            serde_json::to_string(credential).unwrap(),
        )
        .await
        .0
    }

    /// Signs up a new browser; returns it and its account id.
    async fn signed_up(&self) -> (Browser, uuid::Uuid) {
        let mut browser = Browser::new();
        let (status, options) = self.sign_up_options(&mut browser, "en").await;
        assert_eq!(status, StatusCode::OK);
        let credential = Self::register(&mut browser, &options, ORIGIN);
        assert_eq!(
            self.finish_sign_up(&mut browser, &credential).await,
            StatusCode::NO_CONTENT
        );
        let user = browser.credential.as_ref().unwrap().1.clone();
        (browser, uuid::Uuid::from_slice(&user).unwrap())
    }

    async fn sign_in_options(&self, browser: &mut Browser) -> (StatusCode, Value) {
        let (status, body, _) = self
            .post(
                browser,
                "/api/passkeys/sign-in/options",
                "application/json",
                String::new(),
            )
            .await;
        (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
    }

    /// The passkey's assertion for the options, with the user handle a discoverable passkey returns.
    fn assert(browser: &mut Browser, options: &Value) -> PublicKeyCredential {
        let mut challenge: RequestChallengeResponse =
            serde_json::from_value(options.clone()).unwrap();
        let (credential_id, user) = browser.credential.clone().unwrap();
        challenge.public_key.allow_credentials = vec![AllowCredentials {
            type_: "public-key".into(),
            id: credential_id,
            transports: Some(vec![AuthenticatorTransport::Usb]),
        }];
        let mut assertion = browser
            .authenticator
            .do_authentication(Url::parse(ORIGIN).unwrap(), challenge)
            .unwrap();
        assertion.response.user_handle = Some(user);
        assertion
    }

    async fn finish_sign_in(
        &self,
        browser: &mut Browser,
        assertion: &PublicKeyCredential,
    ) -> (StatusCode, Vec<u8>) {
        let (status, body, _) = self
            .post(
                browser,
                "/api/passkeys/sign-in",
                "application/json",
                serde_json::to_string(assertion).unwrap(),
            )
            .await;
        (status, body)
    }

    async fn sign_in(&self, browser: &mut Browser) -> (StatusCode, Vec<u8>) {
        let (status, options) = self.sign_in_options(browser).await;
        assert_eq!(status, StatusCode::OK);
        let assertion = Self::assert(browser, &options);
        self.finish_sign_in(browser, &assertion).await
    }

    async fn count(&self, table: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn events(&self, r#type: &str, outcome: &str, account: Option<uuid::Uuid>) -> i64 {
        let (sql, account) = match account {
            Some(account) => (
                "SELECT COUNT(*) FROM security_event WHERE type = ? AND outcome = ? AND account_id = ?",
                Some(account.hyphenated().to_string()),
            ),
            None => (
                "SELECT COUNT(*) FROM security_event WHERE type = ? AND outcome = ? AND account_id IS NULL",
                None,
            ),
        };
        let mut query = sqlx::query_scalar(sql).bind(r#type).bind(outcome);
        if let Some(account) = account {
            query = query.bind(account);
        }
        query.fetch_one(&self.pool).await.unwrap()
    }

    async fn account(&self, browser: &Browser) -> Value {
        let request = Request::get("/api/account")
            .header(header::COOKIE, browser.cookies())
            .body(Body::empty())
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        serde_json::from_slice(&body_bytes(response).await).unwrap()
    }
}

// Sign-up

// The installed apps' browser sign-in

use beelot_server::auth::native::challenge_of;

const APP_REDIRECT: &str = "http://127.0.0.1:53682/callback";
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";

fn authorize_path(redirect: &str, challenge: &str, state: &str) -> String {
    format!(
        "/api/app/authorize?redirect_uri={}&state={state}&code_challenge={challenge}&code_challenge_method=S256",
        url::form_urlencoded::byte_serialize(redirect.as_bytes()).collect::<String>()
    )
}

impl World {
    async fn authorize(
        &self,
        browser: &mut Browser,
        path: &str,
    ) -> (StatusCode, axum::http::HeaderMap) {
        let request = Request::get(path)
            .header(header::COOKIE, browser.cookies())
            .body(Body::empty())
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        if let Some(app) = set_cookie(&response, "BEELOT_APP") {
            browser.app = Some(cookie_value(&app)).filter(|value| !value.is_empty());
        }
        (response.status(), response.headers().clone())
    }

    async fn token(&self, body: Value, bearer: Option<&str>) -> (StatusCode, Vec<u8>) {
        let mut request = Request::post("/api/app/token")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", "203.0.113.7");
        if let Some(bearer) = bearer {
            request = request.header(header::AUTHORIZATION, format!("Bearer {bearer}"));
        }
        let response = self
            .app
            .clone()
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        (response.status(), body_bytes(response).await)
    }

    async fn bearer_signed_in(&self, token: &str) -> bool {
        let request = Request::get("/api/account")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let account: Value = serde_json::from_slice(&body_bytes(response).await).unwrap();
        account["signedIn"] == Value::Bool(true)
    }
}

fn code_of(redirect: &str) -> (String, String) {
    let url = Url::parse(redirect).unwrap();
    let pairs: std::collections::HashMap<String, String> = url.query_pairs().into_owned().collect();
    (pairs["code"].clone(), pairs["state"].clone())
}

#[tokio::test]
async fn an_app_signs_in_through_the_browser_and_gets_a_token_once() {
    let world = world().await;
    let challenge = challenge_of(VERIFIER);
    let mut browser = Browser::new();
    let (status, headers) = world
        .authorize(
            &mut browser,
            &authorize_path(APP_REDIRECT, &challenge, "st4te"),
        )
        .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers[header::LOCATION], "/?app-sign-in");
    assert!(browser.app.is_some(), "the request is named by a cookie");

    let (mut signed_in, user) = world.signed_up().await;
    signed_in.app = browser.app.clone();
    let (status, options) = world.sign_in_options(&mut signed_in).await;
    assert_eq!(status, StatusCode::OK);
    let assertion = World::assert(&mut signed_in, &options);
    let (status, body) = world.finish_sign_in(&mut signed_in, &assertion).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "the app's answer is the loopback address, not a browser session"
    );
    let redirect = serde_json::from_slice::<Value>(&body).unwrap()["redirect"]
        .as_str()
        .unwrap()
        .to_owned();
    let (code, state) = code_of(&redirect);
    assert_eq!(state, "st4te");
    assert!(redirect.starts_with(APP_REDIRECT));
    assert!(signed_in.app.is_none(), "the request cookie is cleared");
    let _ = user;

    let (status, body) = world
        .token(
            serde_json::json!({"code": code, "verifier": VERIFIER, "redirect_uri": APP_REDIRECT}),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let token = serde_json::from_slice::<Value>(&body).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        world.bearer_signed_in(&token).await,
        "the token is a signed-in session"
    );

    let (status, _) = world
        .token(
            serde_json::json!({"code": code, "verifier": VERIFIER, "redirect_uri": APP_REDIRECT}),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "a code works once");
}

#[tokio::test]
async fn a_code_is_bound_to_its_verifier_and_redirect_and_expires() {
    let world = world().await;
    let challenge = challenge_of(VERIFIER);
    let other_verifier = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let cases = [
        ("wrong verifier", other_verifier, APP_REDIRECT, 0),
        ("wrong redirect", VERIFIER, "http://[::1]:53682/callback", 0),
        ("expired", VERIFIER, APP_REDIRECT, 61),
    ];
    for (name, verifier, redirect, wait) in cases {
        let mut browser = Browser::new();
        world
            .authorize(&mut browser, &authorize_path(APP_REDIRECT, &challenge, "s"))
            .await;
        let app_cookie = browser.app.clone();
        let (mut browser, _) = world.signed_up().await;
        browser.app = app_cookie;
        let (_, options) = world.sign_in_options(&mut browser).await;
        let assertion = World::assert(&mut browser, &options);
        let (status, body) = world.finish_sign_in(&mut browser, &assertion).await;
        assert_eq!(status, StatusCode::OK);
        let (code, _) = code_of(
            serde_json::from_slice::<Value>(&body).unwrap()["redirect"]
                .as_str()
                .unwrap(),
        );
        world.clock.advance(Duration::seconds(wait));
        let (status, _) = world
            .token(
                serde_json::json!({"code": code, "verifier": verifier, "redirect_uri": redirect}),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{name}");
        world.clock.advance(Duration::seconds(-wait));
    }
}

#[tokio::test]
async fn only_loopback_addresses_with_s256_are_accepted_to_start_a_sign_in() {
    let world = world().await;
    let challenge = challenge_of(VERIFIER);
    for redirect in [
        "https://127.0.0.1:53682/callback",
        "http://localhost:53682/callback",
        "http://203.0.113.7:53682/callback",
        "http://127.0.0.1/callback",
        "http://127.0.0.1:53682/other",
    ] {
        let mut browser = Browser::new();
        let (status, _) = world
            .authorize(&mut browser, &authorize_path(redirect, &challenge, "s"))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{redirect}");
        assert!(browser.app.is_none());
    }
    let mut browser = Browser::new();
    let path = format!(
        "/api/app/authorize?redirect_uri={APP_REDIRECT}&state=s&code_challenge={challenge}&code_challenge_method=plain"
    );
    assert_eq!(
        world.authorize(&mut browser, &path).await.0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn a_browser_already_signed_in_gets_no_code_without_its_passkey() {
    // A program on the computer that opens the authorize address must not receive a session's code: the player
    // confirms with the passkey on the page that says the sign-in is for the app.
    let world = world().await;
    let (mut browser, _) = world.signed_up().await;
    let challenge = challenge_of(VERIFIER);
    let (status, headers) = world
        .authorize(&mut browser, &authorize_path(APP_REDIRECT, &challenge, "s"))
        .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers[header::LOCATION], "/?app-sign-in");
    assert!(browser.app.is_some());
    assert!(
        !headers[header::LOCATION]
            .to_str()
            .unwrap()
            .starts_with(APP_REDIRECT)
    );
}

#[tokio::test]
async fn a_sign_in_without_an_app_request_is_answered_as_before() {
    let world = world().await;
    let (mut browser, _) = world.signed_up().await;
    let (_, options) = world.sign_in_options(&mut browser).await;
    let assertion = World::assert(&mut browser, &options);
    let request = Request::post("/api/passkeys/sign-in")
        .header(header::COOKIE, browser.cookies())
        .header("X-XSRF-TOKEN", CSRF)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-forwarded-for", "203.0.113.7")
        .body(Body::from(serde_json::to_string(&assertion).unwrap()))
        .unwrap();
    let response = world.app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(
        set_cookie(&response, "BEELOT_SESSION").is_some(),
        "a browser session, as before"
    );
    assert!(body_bytes(response).await.is_empty());
}

#[tokio::test]
async fn signing_out_ends_the_bearer_session_on_the_server() {
    let world = world().await;
    let challenge = challenge_of(VERIFIER);
    let mut browser = Browser::new();
    world
        .authorize(&mut browser, &authorize_path(APP_REDIRECT, &challenge, "s"))
        .await;
    let app_cookie = browser.app.clone();
    let (mut browser, _) = world.signed_up().await;
    browser.app = app_cookie;
    let (_, options) = world.sign_in_options(&mut browser).await;
    let assertion = World::assert(&mut browser, &options);
    let (_, body) = world.finish_sign_in(&mut browser, &assertion).await;
    let (code, _) = code_of(
        serde_json::from_slice::<Value>(&body).unwrap()["redirect"]
            .as_str()
            .unwrap(),
    );
    let (_, body) = world
        .token(
            serde_json::json!({"code": code, "verifier": VERIFIER, "redirect_uri": APP_REDIRECT}),
            None,
        )
        .await;
    let token = serde_json::from_slice::<Value>(&body).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = world.count("session").await;

    let request = Request::delete("/api/app/session")
        .header(header::COOKIE, browser.cookies())
        .header("X-XSRF-TOKEN", CSRF)
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        world.app.clone().oneshot(request).await.unwrap().status(),
        StatusCode::UNAUTHORIZED,
        "a cookie cannot end an app's session"
    );

    let request = Request::delete("/api/app/session")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        world.app.clone().oneshot(request).await.unwrap().status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(world.count("session").await, before - 1);
    assert!(!world.bearer_signed_in(&token).await, "the server ended it");
}
