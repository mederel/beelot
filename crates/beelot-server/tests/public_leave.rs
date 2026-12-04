//! Leaving a public match (US-231): a repeated leaver waits before the next public table, and is told how long.

mod common;
#[path = "common/db.rs"]
mod db;

use axum::body::Body;
use axum::http::StatusCode;
use axum::http::{Request, header};
use beelot_server::app::router;
use beelot_server::auth::sessions;
use beelot_server::clock::Clock;
use beelot_server::config::Config;
use beelot_server::db::accounts::{self, Account};
use beelot_server::db::leaves;
use common::{advance, body_json, state_with};
use serde_json::json;
use tower::ServiceExt;
use uuid::Uuid;

async fn quick_match(app: &axum::Router, session: &str) -> (StatusCode, serde_json::Value) {
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/matchmaking/quick-match")
                .header(header::CONTENT_TYPE, "application/json")
                .header(
                    header::COOKIE,
                    format!("BEELOT_SESSION={session}; XSRF-TOKEN=token"),
                )
                .header("x-xsrf-token", "token")
                .body(Body::from(
                    json!({ "variant": "CLASSIC", "playerName": "Ana" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    (status, body_json(response).await)
}

#[tokio::test]
async fn a_repeated_leaver_waits_and_is_told_how_long() {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let app = router(state.with_pool(pool.clone()));
    let account = Account::new(Uuid::new_v4(), "Ana".into(), clock.now());
    accounts::insert(&pool, &account).await.unwrap();
    let session = sessions::start(&pool, account.id, clock.now())
        .await
        .unwrap();

    // Nothing left yet: a table is found.
    let (status, _) = quick_match(&app, &session).await;
    assert_eq!(status, StatusCode::CREATED);

    // The first leave is forgiven.
    leaves::record(&pool, account.id, Uuid::new_v4(), clock.now())
        .await
        .unwrap();
    let (status, _) = quick_match(&app, &session).await;
    assert_eq!(status, StatusCode::CREATED);

    // The second one makes a wait, explained with its length.
    leaves::record(&pool, account.id, Uuid::new_v4(), clock.now())
        .await
        .unwrap();
    let (status, body) = quick_match(&app, &session).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "leaver-wait");
    assert_eq!(body["params"]["minutes"], "5");

    // The wait runs out.
    advance(&clock, time::Duration::minutes(5)).await;
    let (status, _) = quick_match(&app, &session).await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn a_leave_is_counted_once_per_match_and_forgotten_after_the_window() {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let window = state.config.limits.leave_window;
    let account = Account::new(Uuid::new_v4(), "Ben".into(), clock.now());
    accounts::insert(&pool, &account).await.unwrap();
    let a_match = Uuid::new_v4();
    leaves::record(&pool, account.id, a_match, clock.now())
        .await
        .unwrap();
    leaves::record(&pool, account.id, a_match, clock.now())
        .await
        .unwrap();
    assert_eq!(leaves::count(&pool, account.id).await.unwrap(), 1);
    let now = clock.now();
    let recent = leaves::since(&pool, account.id, now - window)
        .await
        .unwrap();
    assert_eq!(recent.len(), 1);
    let later = now + window + time::Duration::seconds(1);
    assert!(
        leaves::since(&pool, account.id, later - window)
            .await
            .unwrap()
            .is_empty()
    );
}
