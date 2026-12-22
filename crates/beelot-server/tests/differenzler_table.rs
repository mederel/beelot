//! Differenzler through the API (US-222): the player count of a new table, what the snapshot shows of the predictions
//! and the penalties, and public tables.

mod common;

use axum::Router;
use axum::http::StatusCode;
use beelot_game::bot::strategies;
use beelot_game::{Difficulty, Variant};
use beelot_server::api::{Viewer, snapshot};
use beelot_server::app::router;
use beelot_server::tables::finished::FinishedMatch;
use beelot_server::tables::{Action, Actor, Lobby, Table, TableSetup, local_seats};
use common::{call, get_request, json_request, test_state};
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-11-29 12:00 UTC);

async fn create(app: &Router, body: Value) -> (StatusCode, Value) {
    call(app, json_request("POST", "/api/tables", None, body)).await
}

async fn read(app: &Router, access: &Value) -> Value {
    let uri = format!("/api/tables/{}", access["tableId"].as_str().unwrap());
    let token = access["playerToken"].as_str().unwrap();
    let (status, body) = call(app, get_request(&uri, Some(token))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

fn solo(players: usize) -> Table {
    Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(None).unwrap(),
            Variant::Differenzler,
            false,
            false,
            0,
        )
        .with_differenzler_players(players),
        TableSetup::seeded(5).with_strategy(strategies::for_difficulty(Difficulty::Relaxed)),
        T0,
    )
}

fn view(table: &Table, viewer: Viewer) -> Value {
    serde_json::to_value(snapshot(table, viewer, T0)).unwrap()
}

#[tokio::test]
async fn a_solo_table_of_three_is_created_with_twelve_cards_each() {
    let app = router(test_state());
    let body = json!({"kind": "LOCAL", "variant": "DIFFERENZLER", "differenzlerPlayers": 3});
    let (status, access) = create(&app, body).await;
    assert_eq!(status, StatusCode::CREATED, "{access}");
    let seen = read(&app, &access).await;
    assert_eq!(seen["table"]["differenzlerPlayers"], 3);
    assert_eq!(seen["table"]["seats"].as_array().unwrap().len(), 3);
    assert_eq!(seen["table"]["variantLabel"], "Differenzler");
    assert_eq!(seen["table"]["hints"], false);
    assert_eq!(seen["bidding"]["hand"].as_array().unwrap().len(), 12);
    assert_eq!(seen["differenzler"]["seats"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn a_table_is_of_four_unless_asked_and_only_three_or_four_are_accepted() {
    let app = router(test_state());
    let (status, access) = create(&app, json!({"kind": "LOCAL", "variant": "DIFFERENZLER"})).await;
    assert_eq!(status, StatusCode::CREATED, "{access}");
    assert_eq!(read(&app, &access).await["table"]["differenzlerPlayers"], 4);
    for players in [2, 5, -1] {
        let body =
            json!({"kind": "LOCAL", "variant": "DIFFERENZLER", "differenzlerPlayers": players});
        let (status, _) = create(&app, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{players}");
    }
}

#[tokio::test]
async fn a_pass_and_play_table_of_three_takes_three_names_and_refuses_a_fourth() {
    let app = router(test_state());
    let body = json!({"kind": "LOCAL", "variant": "DIFFERENZLER", "differenzlerPlayers": 3,
        "seats": ["Ana", "Ben", "Cleo"]});
    let (status, access) = create(&app, body).await;
    assert_eq!(status, StatusCode::CREATED, "{access}");
    assert_eq!(read(&app, &access).await["table"]["passAndPlay"], true);
    let body = json!({"kind": "LOCAL", "variant": "DIFFERENZLER", "differenzlerPlayers": 3,
        "seats": ["Ana", "Ben", "Cleo", "Dan"]});
    let (status, refused) = create(&app, body).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["code"], "too-many-seated", "{refused}");
}

#[tokio::test]
async fn a_public_table_has_four_seats() {
    let app = router(test_state());
    let body = json!({"variant": "DIFFERENZLER", "playerName": "Ana"});
    let (status, access) = call(
        &app,
        json_request("POST", "/api/matchmaking/quick-match", None, body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{access}");
    let seen = read(&app, &access).await;
    assert_eq!(seen["table"]["differenzlerPlayers"], 4);
    assert_eq!(seen["table"]["publicTable"], true);
    assert!(seen.get("differenzler").is_none(), "nothing is dealt yet");
}

#[test]
fn the_snapshot_shows_the_trump_card_the_predictions_and_no_team() {
    let mut table = solo(4);
    let seen = view(&table, Viewer::Device);
    let game = &seen["differenzler"];
    assert_eq!((&game["deal"], &game["deals"]), (&json!(1), &json!(12)));
    assert!(game["trumpCard"]["rank"].is_string(), "{game}");
    assert_eq!(game["seats"][0]["prediction"], Value::Null);
    assert_eq!(game["seats"][0]["total"], 0);
    assert_eq!(game["seats"][0]["place"], Value::Null);

    table
        .apply(Actor::Device, Action::Predict { points: 40 }, T0)
        .unwrap();
    let seen = view(&table, Viewer::Device);
    assert_eq!(seen["differenzler"]["seats"][0]["prediction"], 40);
    for seat in seen["differenzler"]["seats"].as_array().unwrap() {
        assert!(seat["prediction"].is_number(), "bots predicted: {seat}");
    }
    for seat in seen["board"]["seats"].as_array().unwrap() {
        assert_eq!(seat["team"], "", "{seat}");
    }
    assert_eq!(seen["board"]["declaringTeam"], "");
}

#[test]
fn a_spectator_sees_the_predictions_and_the_trump_card_but_no_hand() {
    let table = solo(4);
    let seen = view(&table, Viewer::Spectator);
    assert_eq!(seen["bidding"]["hand"], json!([]));
    assert_eq!(seen["bidding"]["dealt"], json!([]));
    assert!(seen["differenzler"]["trumpCard"].is_object());
}

/// The cards of every round (US-276): as many records as rounds, one card from each seat in every trick.
fn assert_cards(finished: &FinishedMatch, seats: usize) {
    assert_eq!(finished.hands.len(), finished.rounds.len());
    for hand in &finished.hands {
        assert!(!hand.tricks.is_empty());
        assert!(hand.tricks.iter().all(|trick| trick.cards.len() == seats));
    }
}

#[test]
fn a_finished_match_shows_the_places_and_the_trump_card_goes_with_the_first_lead() {
    let mut table = solo(3);
    let mut hidden = false;
    let mut finished = None;
    for turn in 0.. {
        assert!(turn < 3_000, "the match does not end");
        if table.match_score().is_some_and(|score| score.complete()) {
            break;
        }
        let action = match table.board() {
            None => Action::Predict { points: 40 },
            Some(board) if board.round_result().is_some() => Action::NextRound,
            Some(board) if board.reviewing_completed_trick() => Action::ContinueTrick,
            Some(board) => {
                if board.completed_tricks() > 0 {
                    let seen = view(&table, Viewer::Device);
                    assert!(seen["differenzler"].get("trumpCard").is_none());
                    hidden = true;
                }
                let card = board.legal_cards(board.active_seat())[0];
                Action::Card {
                    rank: card.rank.label().into(),
                    suit: card.suit,
                    declare: None,
                }
            }
        };
        let outcome = table.apply(Actor::Device, action, T0).unwrap();
        finished = outcome.finished.or(finished);
    }
    assert!(hidden);
    assert_cards(&finished.unwrap(), 3);
    let seen = view(&table, Viewer::Device);
    assert_eq!(seen["differenzler"]["deal"], 12);
    let mut places: Vec<u64> = seen["differenzler"]["seats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|seat| seat["place"].as_u64().unwrap())
        .collect();
    places.sort_unstable();
    assert_eq!(places, [1, 2, 3]);
    assert!(seen["match"].get("recap").is_none());
    assert_eq!(seen["match"]["winner"], Value::Null);
}
