//! `GET /api/lobby/activity` (US-229): the players waiting and the public tables in play, kept for a few seconds.

mod common;

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use beelot_server::app::router;
use beelot_server::config::Config;
use common::{body_bytes, state_with};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn activity(app: &axum::Router) -> Value {
    let response = app
        .clone()
        .oneshot(
            Request::get("/api/lobby/activity")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&body_bytes(response).await).unwrap()
}

#[tokio::test]
async fn the_counts_are_read_once_in_their_lifetime_and_hold_no_names() {
    let mut config = Config::default();
    config.limits.lobby_activity_cache = Duration::from_secs(3600);
    let (state, _) = state_with(config);
    let registry = state.registry.clone();
    let app = router(state);
    assert_eq!(activity(&app).await, json!({ "waiting": 0, "tables": 0 }));
    registry
        .quick_match("Ana", beelot_game::Variant::Classic, None)
        .await
        .unwrap();
    // Still the first reading: the answer is cached.
    assert_eq!(activity(&app).await, json!({ "waiting": 0, "tables": 0 }));
}

#[tokio::test]
async fn a_player_waiting_is_counted_without_a_name() {
    let (state, _) = state_with(Config::default());
    state
        .registry
        .quick_match("Ana", beelot_game::Variant::Classic, None)
        .await
        .unwrap();
    let body = activity(&router(state)).await;
    assert_eq!(body, json!({ "waiting": 1, "tables": 0 }));
}
