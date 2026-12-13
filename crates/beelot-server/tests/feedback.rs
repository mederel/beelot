//! "Was this game fun?" (US-245): the answers are counted by day, game and language, and nothing else is kept.

mod common;
#[path = "common/db.rs"]
mod db;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use beelot_server::app::router;
use beelot_server::db::feedback;
use common::test_state;
use time::macros::date;
use tower::ServiceExt;

fn answer(body: &'static str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/api/feedback/fun")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn answers_are_counted_by_day_game_and_language() {
    let pool = db::test_pool().await;
    let app = router(test_state().with_pool(pool.clone()));
    let yes = r#"{"fun":true,"variant":"CONTREE","language":"fr"}"#;
    for body in [
        yes,
        yes,
        r#"{"fun":false,"variant":"CONTREE","language":"fr"}"#,
    ] {
        let response = app.clone().oneshot(answer(body)).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }
    let day = date!(2026 - 10 - 24);
    assert_eq!(
        feedback::total(&pool, day, "CONTREE", "fr", true)
            .await
            .unwrap(),
        2
    );
    assert_eq!(
        feedback::total(&pool, day, "CONTREE", "fr", false)
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        feedback::total(&pool, day, "CLASSIC", "fr", true)
            .await
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn an_unknown_game_language_or_shape_is_refused() {
    let app = router(test_state());
    for body in [
        r#"{"fun":true,"variant":"POKER","language":"fr"}"#,
        r#"{"fun":true,"variant":"CLASSIC","language":"xx"}"#,
        r#"{"fun":"maybe","variant":"CLASSIC","language":"fr"}"#,
        r#"{"variant":"CLASSIC","language":"fr"}"#,
    ] {
        let response = app.clone().oneshot(answer(body)).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{body}");
    }
}
