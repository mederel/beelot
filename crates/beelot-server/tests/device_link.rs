//! A new device joins an account (US-314), through the router, on MariaDB: a code shown on the new device is approved with
//! the signed-in device's passkey, and the new device collects its token once. The helpers are the passkey tests' (a copy).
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

use beelot_server::auth::native::canonical_link_code;

impl World {
    async fn bearer_signed_in(&self, token: &str) -> bool {
        let request = Request::get("/api/account")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let account: Value = serde_json::from_slice(&body_bytes(response).await).unwrap();
        account["signedIn"] == Value::Bool(true)
    }

    async fn post_json(&self, path: &str, body: Value) -> (StatusCode, Vec<u8>) {
        let request = Request::post(path)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", "203.0.113.7")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        (response.status(), body_bytes(response).await)
    }

    /// A new device asks for its code and keeps its secret.
    async fn start_link(&self) -> (String, String) {
        let (status, body) = self.post_json("/api/link/start", Value::Null).await;
        assert_eq!(status, StatusCode::OK);
        let started: Value = serde_json::from_slice(&body).unwrap();
        (
            started["code"].as_str().unwrap().to_owned(),
            started["secret"].as_str().unwrap().to_owned(),
        )
    }

    /// The signed-in device's approval: its options, then its passkey's answer, with the code it approves.
    async fn approve(&self, browser: &mut Browser, code: &str) -> StatusCode {
        let (status, body, _) = self
            .post(
                browser,
                "/api/link/approve/options",
                "application/json",
                json!({"code": code}).to_string(),
            )
            .await;
        if status != StatusCode::OK {
            return status;
        }
        let options: Value = serde_json::from_slice(&body).unwrap();
        let assertion = World::assert(browser, &options["options"]);
        let (status, _, _) = self
            .post(
                browser,
                "/api/link/approve",
                "application/json",
                json!({"code": code, "ceremony": options["ceremony"], "assertion": assertion})
                    .to_string(),
            )
            .await;
        status
    }

    async fn collect(&self, secret: &str) -> (StatusCode, Vec<u8>) {
        self.post_json("/api/link/collect", json!({"secret": secret}))
            .await
    }
}

use serde_json::json;

#[tokio::test]
async fn a_new_device_joins_with_the_passkey_of_a_signed_in_device_and_collects_once() {
    let world = world().await;
    let (code, secret) = world.start_link().await;
    assert_eq!(canonical_link_code(&code).map(|c| c.len()), Some(8));

    let (mut approver, _) = world.signed_up().await;
    assert_eq!(
        world.collect(&secret).await.0,
        StatusCode::ACCEPTED,
        "waits for the approval"
    );
    assert_eq!(
        world
            .approve(&mut approver, &code.to_ascii_lowercase())
            .await,
        StatusCode::NO_CONTENT
    );

    let (status, body) = world.collect(&secret).await;
    assert_eq!(status, StatusCode::OK);
    let token = serde_json::from_slice::<Value>(&body).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        world.bearer_signed_in(&token).await,
        "the new device is signed in"
    );
    assert_eq!(
        world.collect(&secret).await.0,
        StatusCode::GONE,
        "collected once"
    );
}

#[tokio::test]
async fn a_link_is_approved_only_by_its_own_account_and_only_once() {
    let world = world().await;
    let (code, secret) = world.start_link().await;
    let (mut approver, _) = world.signed_up().await;
    let (mut other, _) = world.signed_up().await;

    // The other account answers the approver's options: its passkey is not the approver's account.
    let (status, body, _) = world
        .post(
            &mut approver,
            "/api/link/approve/options",
            "application/json",
            json!({"code": code}).to_string(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let options: Value = serde_json::from_slice(&body).unwrap();
    let assertion = World::assert(&mut other, &options["options"]);
    let (status, _, _) = world
        .post(
            &mut approver,
            "/api/link/approve",
            "application/json",
            json!({"code": code, "ceremony": options["ceremony"], "assertion": assertion})
                .to_string(),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        world.collect(&secret).await.0,
        StatusCode::ACCEPTED,
        "still waiting"
    );

    assert_eq!(
        world.approve(&mut approver, &code).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        world.approve(&mut other, &code).await,
        StatusCode::BAD_REQUEST,
        "approved once"
    );
}

#[tokio::test]
async fn a_link_expires_after_five_minutes_and_a_signed_out_device_cannot_approve() {
    let world = world().await;
    let (code, secret) = world.start_link().await;
    let (mut approver, _) = world.signed_up().await;
    world.clock.advance(Duration::seconds(301));
    assert_eq!(
        world.approve(&mut approver, &code).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(world.collect(&secret).await.0, StatusCode::GONE);

    let (code, _) = world.start_link().await;
    let (status, _) = world
        .post_json("/api/link/approve/options", json!({"code": code}))
        .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "approval needs a signed-in device"
    );
}
