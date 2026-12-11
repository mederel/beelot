//! The debug file of a game (US-262): one JSON file with everything needed to replay a table offline, for the players of
//! the table only.

mod common;

use axum::Router;
use axum::http::StatusCode;
use beelot_server::app::router;
use beelot_server::config::Config;
use beelot_table::DebugFile;
use common::{body_bytes, call, get_request, json_request, state_with};
use serde_json::{Value, json};
use tower::ServiceExt;

fn app() -> Router {
    let (state, _clock) = state_with(Config::default());
    router(state)
}

/// A private table with two humans, "Alice" and "Bob", whose match has begun with bots in the other seats; a spectator
/// watches. Returns the table, Alice's token, Bob's, the spectator's.
async fn table_of_two(app: &Router) -> (String, String, String, String) {
    let body = json!({"kind": "PRIVATE", "variant": "CLASSIC", "playerName": "Alice"});
    let (status, created) = call(app, json_request("POST", "/api/tables", None, body)).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let table = created["tableId"].as_str().unwrap().to_owned();
    let alice = created["playerToken"].as_str().unwrap().to_owned();
    let code = created["code"].as_str().unwrap().to_owned();
    let join = json!({"code": code, "playerName": "Bob"});
    let (status, joined) = call(app, json_request("POST", "/api/tables/join", None, join)).await;
    assert_eq!(status, StatusCode::CREATED, "{joined}");
    let bob = joined["playerToken"].as_str().unwrap().to_owned();
    let uri = format!("/api/tables/{table}/actions");
    let allow = json!({"type": "spectators", "allowed": true});
    let (status, body) = call(app, json_request("POST", &uri, Some(&alice), allow)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let watch = json!({"code": code});
    let (status, watching) =
        call(app, json_request("POST", "/api/tables/watch", None, watch)).await;
    assert_eq!(status, StatusCode::CREATED, "{watching}");
    let spectator = watching["playerToken"].as_str().unwrap().to_owned();
    for token in [&alice, &bob] {
        let ready = json!({"type": "ready", "ready": true});
        call(app, json_request("POST", &uri, Some(token), ready)).await;
    }
    let start = json!({"type": "start", "fillWithBots": true});
    let (status, body) = call(app, json_request("POST", &uri, Some(&alice), start)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    (table, alice, bob, spectator)
}

async fn download(app: &Router, table: &str, token: Option<&str>) -> axum::response::Response {
    let uri = format!("/api/tables/{table}/debug-file");
    app.clone().oneshot(get_request(&uri, token)).await.unwrap()
}

#[tokio::test]
async fn a_player_downloads_the_file_of_their_table_with_the_other_humans_renamed() {
    let app = app();
    let (table, alice, _bob, _spectator) = table_of_two(&app).await;
    let response = download(&app, &table, Some(&alice)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers().clone();
    let disposition = headers["content-disposition"].to_str().unwrap();
    assert!(
        disposition.starts_with("attachment; filename=\"beelot-game-classic-2026-10-24"),
        "{disposition}"
    );
    assert_eq!(headers["cache-control"], "no-store");
    assert_eq!(headers["x-robots-tag"], "noindex");

    let text = String::from_utf8(body_bytes(response).await).unwrap();
    assert!(text.contains("Alice"));
    assert!(!text.contains("Bob"), "the other human keeps their name");
    let file: DebugFile = serde_json::from_str(&text).unwrap();
    assert_eq!(file.format, "beelot-debug-1");
    assert_eq!(file.table.id.to_string(), table);
    assert!(
        file.seats
            .iter()
            .any(|seat| seat.you && seat.name == "Alice")
    );
    assert!(!file.entries.is_empty());
    file.check().expect("the file replays");
}

#[tokio::test]
async fn the_other_player_gets_their_own_view_of_the_names() {
    let app = app();
    let (table, _alice, bob, _spectator) = table_of_two(&app).await;
    let response = download(&app, &table, Some(&bob)).await;
    let text = String::from_utf8(body_bytes(response).await).unwrap();
    assert!(text.contains("Bob"));
    assert!(!text.contains("Alice"));
}

#[tokio::test]
async fn a_spectator_a_stranger_and_a_missing_token_are_refused() {
    let app = app();
    let (table, _alice, _bob, spectator) = table_of_two(&app).await;
    for token in [Some(spectator.as_str()), Some("not-a-token"), None] {
        let response = download(&app, &table, token).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{token:?}");
    }
}

#[tokio::test]
async fn an_unknown_table_is_not_found() {
    let app = app();
    let (_table, alice, _bob, _spectator) = table_of_two(&app).await;
    for id in ["00000000-0000-4000-8000-000000000000", "nope"] {
        let response = download(&app, id, Some(&alice)).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{id}");
    }
}

#[tokio::test]
async fn a_solo_table_keeps_every_name_and_replays() {
    let app = app();
    let body = json!({"kind": "LOCAL", "variant": "CONTREE", "difficulty": "RELAXED"});
    let (_, created) = call(&app, json_request("POST", "/api/tables", None, body)).await;
    let table = created["tableId"].as_str().unwrap();
    let token = created["playerToken"].as_str().unwrap();
    let response = download(&app, table, Some(token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let file: Value = serde_json::from_slice(&body_bytes(response).await).unwrap();
    assert_eq!(file["table"]["kind"], "LOCAL");
    let file: DebugFile = serde_json::from_value(file).unwrap();
    file.check().expect("the file replays");
}
