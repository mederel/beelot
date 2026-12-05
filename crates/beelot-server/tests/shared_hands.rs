//! Shared hands (US-234): a finished round shared by a link, read without an account, and the "what if" of a card.

mod common;
#[path = "common/db.rs"]
mod db;

use axum::Router;
use axum::http::StatusCode;
use beelot_server::app::router;
use beelot_server::config::Config;
use common::{call, get_request, json_request, state_with};
use serde_json::{Value, json};

struct Player {
    table: String,
    token: String,
}

async fn accepted(app: &Router, player: &Player, action: Value) -> Value {
    let uri = format!("/api/tables/{}/actions", player.table);
    let (status, body) = call(app, json_request("POST", &uri, Some(&player.token), action)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// A solo Contrée table, played to the end of its first round.
async fn finished_round(app: &Router, play_on: bool) -> Player {
    let body = json!({"kind": "LOCAL", "variant": "CONTREE", "difficulty": "RELAXED"});
    let (status, created) = call(app, json_request("POST", "/api/tables", None, body)).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let player = Player {
        table: created["tableId"].as_str().unwrap().into(),
        token: created["playerToken"].as_str().unwrap().into(),
    };
    let contract = json!({"type": "contract", "value": 160, "suit": "SPADES"});
    let mut view = accepted(app, &player, contract).await;
    while view["bidding"]["complete"] != true {
        view = accepted(app, &player, json!({"type": "pass"})).await;
    }
    if !play_on {
        return player;
    }
    for _ in 0..64 {
        if view["board"]["roundResult"].is_object() {
            break;
        }
        let action = if view["board"]["reviewingCompletedTrick"] == true {
            json!({"type": "continueTrick"})
        } else {
            let card = view["board"]["legalCards"][0].clone();
            json!({"type": "card", "rank": card["rank"], "suit": card["suit"], "declare": true})
        };
        view = accepted(app, &player, action).await;
    }
    assert!(view["board"]["roundResult"].is_object());
    player
}

async fn app() -> Router {
    let pool = db::test_pool().await;
    let (state, _clock) = state_with(Config::default());
    router(state.with_pool(pool))
}

async fn share(app: &Router, player: &Player) -> (StatusCode, Value) {
    let uri = format!("/api/tables/{}/share-hand", player.table);
    call(
        app,
        json_request("POST", &uri, Some(&player.token), json!({})),
    )
    .await
}

#[tokio::test]
async fn a_finished_round_is_shared_read_without_an_account_and_holds_no_player_data() {
    let app = app().await;
    let player = finished_round(&app, true).await;
    let (status, shared) = share(&app, &player).await;
    assert_eq!(status, StatusCode::OK, "{shared}");
    let token = shared["token"].as_str().unwrap();
    assert_eq!(token.len(), 22);
    assert_eq!(shared["path"], format!("/hand/{token}"));

    let (status, hand) = call(&app, get_request(&format!("/api/hands/{token}"), None)).await;
    assert_eq!(status, StatusCode::OK, "{hand}");
    assert_eq!(hand["tricks"].as_array().unwrap().len(), 8);
    let points = &hand["points"];
    assert_eq!(
        points["northSouth"].as_i64().unwrap() + points["eastWest"].as_i64().unwrap(),
        162
    );
    let text = hand.to_string();
    assert!(!text.contains(&player.table) && !text.contains(&player.token));
    for key in hand.as_object().unwrap().keys() {
        assert!(
            ["variant", "trump", "declarer", "tricks", "points"].contains(&key.as_str()),
            "unexpected field {key}"
        );
    }
}

#[tokio::test]
async fn a_round_that_is_not_over_cannot_be_shared_and_a_stranger_cannot_share() {
    let app = app().await;
    let playing = finished_round(&app, false).await;
    let (status, _) = share(&app, &playing).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let stranger = Player {
        table: playing.table.clone(),
        token: "not-a-token".into(),
    };
    let (status, _) = share(&app, &stranger).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_unknown_token_is_not_found_whatever_is_wrong_with_it() {
    let app = app().await;
    for token in ["short", "AAAAAAAAAAAAAAAAAAAAAA", "AAAAAAAAAAAAAAAAAAAAA!"] {
        let (status, _) = call(&app, get_request(&format!("/api/hands/{token}"), None)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{token}");
    }
}

#[tokio::test]
async fn what_if_plays_another_card_and_the_bots_finish_the_round() {
    let app = app().await;
    let player = finished_round(&app, true).await;
    let (_, shared) = share(&app, &player).await;
    let token = shared["token"].as_str().unwrap();
    let (_, hand) = call(&app, get_request(&format!("/api/hands/{token}"), None)).await;
    let uri = format!("/api/hands/{token}/what-if");

    // The played card gives the round back; a card the seat never held is refused.
    let played = hand["tricks"][7]["cards"][0]["card"].clone();
    let (status, same) = call(
        &app,
        json_request(
            "POST",
            &uri,
            None,
            json!({"trick": 7, "position": 0, "card": played}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{same}");
    assert_eq!(same["tricks"].as_array().unwrap().len(), 8);
    assert_eq!(same["announcements"], false);
    assert_eq!(same["points"], same["original"]);

    let foreign = hand["tricks"][7]["cards"][1]["card"].clone();
    let (status, body) = call(
        &app,
        json_request(
            "POST",
            &uri,
            None,
            json!({"trick": 7, "position": 0, "card": foreign}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"], "illegal-card");

    let (status, _) = call(
        &app,
        json_request(
            "POST",
            &uri,
            None,
            json!({"trick": 9, "position": 0, "card": played}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
