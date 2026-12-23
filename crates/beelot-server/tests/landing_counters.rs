//! The landing-view counters (US-286): off by default, and counting only eligible views when the operator turns them on.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use beelot_server::app::{AppState, router};
use beelot_server::config::Config;
use common::{state_with, test_state};
use tower::ServiceExt;

fn view(path: &str, agent: &str) -> Request<Body> {
    Request::builder()
        .uri(path)
        .header(header::ACCEPT, "text/html,application/xhtml+xml")
        .header(header::USER_AGENT, agent)
        .body(Body::empty())
        .unwrap()
}

async fn views(state: &AppState, requests: Vec<Request<Body>>) {
    for request in requests {
        let response = router(state.clone()).oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}

fn total(state: &AppState, label: &str) -> u64 {
    state
        .measurement
        .totals()
        .into_iter()
        .find(|(name, _)| *name == label)
        .map(|(_, n)| n)
        .unwrap_or(0)
}

#[tokio::test]
async fn the_counters_are_off_by_default() {
    let state = test_state();
    views(&state, vec![view("/en", "Mozilla/5.0 Firefox/140.0")]).await;
    assert!(!state.measurement.enabled());
    assert!(state.measurement.totals().is_empty());
}

#[tokio::test]
async fn an_enabled_counter_counts_the_browser_views_of_each_landing() {
    let config = Config {
        product_counters: true,
        ..Config::default()
    };
    let (state, _) = state_with(config);
    views(
        &state,
        vec![
            view("/en", "Mozilla/5.0 Firefox/140.0"),
            view("/en", "Mozilla/5.0 Firefox/140.0"),
            view("/fr", "Mozilla/5.0 Firefox/140.0"),
            view("/en", "Googlebot/2.1"),
        ],
    )
    .await;
    assert_eq!(total(&state, "landing-en"), 2);
    assert_eq!(total(&state, "landing-fr"), 1);
    assert_eq!(total(&state, "landing-nl"), 0);
}

#[tokio::test]
async fn the_status_page_shows_the_totals_or_that_they_are_off() {
    let config = Config {
        product_counters: true,
        admin_token: "operator-token".to_string(),
        ..Config::default()
    };
    let (state, _) = state_with(config);
    views(&state, vec![view("/nl", "Mozilla/5.0 Firefox/140.0")]).await;
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/admin/status")
                .header(header::AUTHORIZATION, "Bearer operator-token")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = String::from_utf8(common::body_bytes(response).await).unwrap();
    assert!(body.contains("landing-nl: 1"), "{body}");
}
