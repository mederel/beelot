//! The installed apps' minimum version (US-317): an older app gets 426 on the API, and the version stays answerable.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use beelot_server::app::router;
use beelot_server::app_version::{HEADER, Version};
use beelot_server::config::Config;
use common::{body_json, state_with};
use tower::ServiceExt;

fn app(minimum: Option<&str>) -> axum::Router {
    let config = Config {
        app_min_version: minimum.map(|text| Version::parse(text).unwrap()),
        ..Config::default()
    };
    router(state_with(config).0)
}

async fn call(app: &axum::Router, path: &str, version: Option<&str>) -> axum::response::Response {
    let mut request = Request::get(path);
    if let Some(version) = version {
        request = request.header(HEADER, version);
    }
    app.clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn an_app_below_the_minimum_gets_426_and_no_table() {
    let app = app(Some("1.4.0"));
    let response = call(&app, "/api/lobby/activity", Some("1.3.9")).await;
    assert_eq!(response.status(), StatusCode::UPGRADE_REQUIRED);
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert_eq!(
        body_json(response).await,
        serde_json::json!({ "error": "app_update_required", "minVersion": "1.4.0" })
    );
}

#[tokio::test]
async fn an_app_at_or_above_the_minimum_is_served() {
    let app = app(Some("1.4.0"));
    assert_eq!(
        call(&app, "/api/lobby/activity", Some("1.4.0"))
            .await
            .status(),
        StatusCode::OK
    );
    assert_eq!(
        call(&app, "/api/lobby/activity", Some("1.10.0"))
            .await
            .status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn the_web_client_sends_no_header_and_is_never_refused() {
    let app = app(Some("1.4.0"));
    assert_eq!(
        call(&app, "/api/lobby/activity", None).await.status(),
        StatusCode::OK
    );
}

#[tokio::test]
async fn a_malformed_app_version_is_refused_with_400() {
    let app = app(Some("1.4.0"));
    let response = call(&app, "/api/lobby/activity", Some("one.four")).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        body_json(response).await,
        serde_json::json!({ "error": "bad_app_version" })
    );
}

#[tokio::test]
async fn the_version_is_answered_to_an_old_app_with_the_minimum() {
    let app = app(Some("1.4.0"));
    let response = call(&app, "/api/version", Some("1.0.0")).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_json(response).await["minAppVersion"], "1.4.0");
}

#[tokio::test]
async fn without_a_minimum_every_app_is_served() {
    let app = app(None);
    assert_eq!(
        call(&app, "/api/lobby/activity", Some("0.0.1"))
            .await
            .status(),
        StatusCode::OK
    );
}
