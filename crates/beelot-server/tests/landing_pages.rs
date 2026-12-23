//! The landing pages, the sitemap and `robots.txt` (US-227), through the router.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use beelot_server::app::router;
use common::{body_bytes, test_state};
use tower::ServiceExt;

/// The status, the content type, the content security policy and the body of a GET.
async fn get(path: &str) -> (StatusCode, String, String, String) {
    let response = router(test_state())
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .map(|value| value.to_str().unwrap().to_owned())
            .unwrap_or_default()
    };
    let (kind, policy) = (header("content-type"), header("content-security-policy"));
    let status = response.status();
    let body = String::from_utf8(body_bytes(response).await).unwrap();
    (status, kind, policy, body)
}

#[tokio::test]
async fn every_language_has_its_page_under_the_content_security_policy() {
    for code in ["fr", "en", "de", "it", "nl", "hr", "bg", "hy", "el", "ar"] {
        let (status, kind, policy, body) = get(&format!("/{code}")).await;
        assert_eq!(status, StatusCode::OK, "{code}");
        assert!(kind.starts_with("text/html"), "{code}: {kind}");
        assert!(policy.contains("script-src 'self'"), "{code}");
        assert!(body.contains(&format!("<html lang=\"{code}\"")), "{code}");
        assert!(
            body.contains(&format!(
                "<link rel=\"canonical\" href=\"http://localhost:8080/{code}\">"
            )),
            "{code}"
        );
    }
}

#[tokio::test]
async fn the_sitemap_and_robots_use_the_public_url() {
    let (status, kind, _, body) = get("/sitemap.xml").await;
    assert_eq!(status, StatusCode::OK);
    assert!(kind.starts_with("application/xml"), "{kind}");
    assert!(body.contains("<loc>http://localhost:8080/nl</loc>"));

    let (status, kind, _, body) = get("/robots.txt").await;
    assert_eq!(status, StatusCode::OK);
    assert!(kind.starts_with("text/plain"), "{kind}");
    assert!(body.contains("Sitemap: http://localhost:8080/sitemap.xml"));
}

#[tokio::test]
async fn the_stylesheet_of_the_pages_is_served() {
    let (status, kind, _, body) = get("/landing.css").await;
    assert_eq!(status, StatusCode::OK);
    assert!(kind.starts_with("text/css"), "{kind}");
    assert!(body.contains(".play"));
}

#[tokio::test]
async fn the_app_files_of_one_segment_are_still_served() {
    let (status, _, _, _) = get("/favicon.svg").await;
    assert_eq!(status, StatusCode::OK);
}

/// A refresh of a landing page, through a state the test can read: the status and the body.
async fn refresh(state: &beelot_server::app::AppState, path: &str) -> (StatusCode, String) {
    let response = router(state.clone())
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    (
        status,
        String::from_utf8(body_bytes(response).await).unwrap(),
    )
}

#[tokio::test]
async fn a_refresh_of_a_landing_holds_no_table() {
    // A landing is a page of text: loading it, and loading it again, opens no table, so the refresh never deals a second game.
    let state = test_state();
    let before = state.registry.counts();
    let (first_status, first) = refresh(&state, "/fr").await;
    let (second_status, second) = refresh(&state, "/fr").await;
    assert_eq!(first_status, StatusCode::OK);
    assert_eq!(second_status, StatusCode::OK);
    assert_eq!(first, second, "the refresh shows the same page");
    assert_eq!(state.registry.counts(), before, "no table opens");
}
