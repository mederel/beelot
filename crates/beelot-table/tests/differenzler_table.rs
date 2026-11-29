//! A Differenzler table (US-222): three or four players, a prediction each before the cards, twelve deals.

use std::time::Duration;

use beelot_game::{Difficulty, Variant};
use beelot_table::messages::auction_message;
use beelot_table::seats::{Lobby, SeatKind, local_seats};
use beelot_table::{Action, Actor, Outcome, Refusal, Table, TableKind, TableSetup};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-11-29 12:00 UTC);

fn solo(players: usize) -> Table {
    let lobby = Lobby::local(
        local_seats(None).unwrap(),
        Variant::Differenzler,
        false,
        false,
        0,
    )
    .with_differenzler_players(players);
    Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        lobby,
        TableSetup::seeded(5),
        T0,
    )
}

/// A private table of `humans` friends, North its owner, not yet started.
fn waiting(humans: usize) -> Table {
    let lobby = Lobby::private("Ada".into(), None, Variant::Differenzler);
    let mut table = Table::online(
        Uuid::new_v4(),
        TableKind::Private,
        Some("ABC123".into()),
        lobby,
        TableSetup::seeded(5),
        T0,
    );
    for name in ["Bea", "Cyd", "Dee"].iter().take(humans - 1) {
        table.join((*name).into(), None, T0).unwrap();
    }
    table
}

fn started(humans: usize) -> Table {
    let mut table = waiting(humans);
    for seat in 0..humans {
        act(&mut table, seat, Action::Ready { ready: true }).unwrap();
    }
    act(
        &mut table,
        0,
        Action::Start {
            fill_with_bots: true,
        },
    )
    .unwrap();
    table
}

fn act(table: &mut Table, seat: usize, action: Action) -> Result<Outcome, Refusal> {
    table.apply(Actor::Seat(seat), action, T0)
}

fn settings(players: usize) -> Action {
    serde_json::from_value(serde_json::json!({"type": "settings", "differenzlerPlayers": players}))
        .unwrap()
}

fn predict(points: u16) -> Action {
    Action::Predict { points }
}

fn code(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Conflict { code, .. } => code,
        other => panic!("not a conflict: {other:?}"),
    }
}

fn active(table: &Table) -> usize {
    table.bidding().expect("dealt").active_seat()
}

fn sentence(table: &Table) -> String {
    auction_message(table.bidding().unwrap(), Variant::Differenzler, |seat| {
        table.lobby().seat(seat).unwrap().name.clone()
    })
    .english()
    .to_owned()
}

#[test]
fn a_three_player_solo_match_runs_to_its_places() {
    let mut table = solo(3);
    assert_eq!(table.lobby().seat_count(), 3);
    assert!(table.lobby().seat(3).is_none());
    let mut sentences = Vec::new();
    let mut finished = None;
    for turn in 0.. {
        assert!(turn < 3_000, "the match does not end");
        if table.match_score().is_some_and(|score| score.complete()) {
            break;
        }
        let action = match table.board() {
            None => {
                sentences.push(sentence(&table));
                assert_eq!(active(&table), 0, "bots predict by themselves");
                predict(40)
            }
            Some(board) if board.round_result().is_some() => Action::NextRound,
            Some(board) if board.reviewing_completed_trick() => Action::ContinueTrick,
            Some(board) => {
                sentences.push(sentence(&table));
                assert_eq!(board.active_seat(), 0);
                let card = board.legal_cards(0)[0];
                Action::Card {
                    rank: card.rank.label().into(),
                    suit: card.suit,
                    declare: None,
                }
            }
        };
        let outcome = table
            .apply(Actor::Device, action, T0)
            .unwrap_or_else(|refusal| panic!("turn {turn}: {refusal}"));
        finished = finished.or(outcome.finished);
    }
    let finished = finished.expect("the match is handed to the history");
    assert_eq!(finished.winning_team, None);
    assert_eq!(finished.rounds.len(), 12);
    assert_eq!(finished.seats.len(), 3);
    let mut places: Vec<u32> = finished.standings.iter().map(|s| s.place).collect();
    places.sort_unstable();
    assert_eq!(places, [1, 2, 3]);
    for text in &sentences {
        let lower = text.to_lowercase();
        assert!(
            !lower.contains("team") && !lower.contains("partner"),
            "{text}"
        );
    }
    assert!(
        sentences.iter().any(|text| text.contains("trump")),
        "{sentences:?}"
    );
    assert!(
        sentences.iter().any(|text| text.contains(" announces ")),
        "{sentences:?}"
    );

    table.apply(Actor::Device, Action::Rematch, T0).unwrap();
    assert_eq!(table.lobby().seat_count(), 3);
    let score = table.match_score().unwrap();
    assert!(!score.complete());
    assert!(
        score
            .standings()
            .unwrap()
            .iter()
            .all(|standing| standing.total == 0)
    );
}

#[test]
fn undo_takes_back_a_card_and_never_a_prediction() {
    let mut table = solo(4);
    table.apply(Actor::Device, predict(40), T0).unwrap();
    assert!(!table.undo_offered(), "a prediction stands");
    let refused = table.apply(Actor::Device, Action::Undo, T0).unwrap_err();
    assert_eq!(code(refused), "undo-unavailable");
    while table.board().unwrap().reviewing_completed_trick() {
        table
            .apply(Actor::Device, Action::ContinueTrick, T0)
            .unwrap();
    }
    let predictions = table.bidding().unwrap().predictions();
    let hand = table.board().unwrap().hand(0).to_vec();
    let card = table.board().unwrap().legal_cards(0)[0];
    let play = Action::Card {
        rank: card.rank.label().into(),
        suit: card.suit,
        declare: None,
    };
    table.apply(Actor::Device, play, T0).unwrap();
    table.apply(Actor::Device, Action::Undo, T0).unwrap();
    assert_eq!(table.board().unwrap().hand(0), hand.as_slice());
    assert_eq!(table.bidding().unwrap().predictions(), predictions);
}

#[test]
fn predictions_are_refused_out_of_range_and_out_of_turn() {
    let mut table = started(4);
    let seat = active(&table);
    let other = (seat + 1) % 4;
    let refused = act(&mut table, seat, predict(158)).unwrap_err();
    assert_eq!(code(refused), "prediction-too-high");
    let refused = act(&mut table, other, predict(10)).unwrap_err();
    assert_eq!(code(refused), "not-your-turn");
    let refused = act(&mut table, seat, Action::Pass).unwrap_err();
    assert_eq!(code(refused), "invalid-bid");
    act(&mut table, seat, predict(157)).unwrap();
    assert_eq!(table.bidding().unwrap().predictions()[seat], Some(157));

    let lobby = Lobby::local(
        local_seats(None).unwrap(),
        Variant::Classic,
        false,
        false,
        1_000,
    );
    let mut classic = Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        lobby,
        TableSetup::seeded(5),
        T0,
    );
    let refused = classic.apply(Actor::Device, predict(10), T0).unwrap_err();
    assert_eq!(code(refused), "prediction-only-in-differenzler");
}

#[test]
fn the_owner_sets_three_players_before_the_start_when_the_fourth_seat_is_free() {
    let mut table = waiting(4);
    let refused = act(&mut table, 0, settings(3)).unwrap_err();
    assert_eq!(code(refused), "too-many-seated");

    // Three seated, one of them in the fourth seat: that seat is still taken.
    let mut table = waiting(3);
    act(&mut table, 2, Action::Seat { position: 3 }).unwrap();
    let refused = act(&mut table, 0, settings(3)).unwrap_err();
    assert_eq!(code(refused), "too-many-seated");
    act(&mut table, 3, Action::Seat { position: 2 }).unwrap();
    let refused = act(&mut table, 1, settings(3)).unwrap_err();
    assert_eq!(code(refused), "owner-only");
    let refused = act(&mut table, 0, settings(5)).unwrap_err();
    assert_eq!(code(refused), "invalid-player-count");
    act(&mut table, 0, settings(3)).unwrap();
    assert_eq!(table.lobby().seat_count(), 3);
    assert_eq!(table.lobby().differenzler_players(), 3);
    let refused = table.join("Dee".into(), None, T0).unwrap_err();
    assert_eq!(code(refused), "table-full");
    for seat in 0..3 {
        act(&mut table, seat, Action::Ready { ready: true }).unwrap();
    }
    act(
        &mut table,
        0,
        Action::Start {
            fill_with_bots: false,
        },
    )
    .unwrap();
    assert_eq!(table.bidding().unwrap().hand(0).len(), 12);
}

#[test]
fn only_differenzler_has_a_player_count() {
    let lobby = Lobby::private("Ada".into(), None, Variant::Classic);
    let mut table = Table::online(
        Uuid::new_v4(),
        TableKind::Private,
        Some("ABC123".into()),
        lobby,
        TableSetup::seeded(5),
        T0,
    );
    let refused = act(&mut table, 0, settings(3)).unwrap_err();
    assert_eq!(code(refused), "player-count-only-in-differenzler");
    assert_eq!(table.lobby().seat_count(), 4);
}

#[test]
fn a_table_restored_mid_prediction_keeps_the_predictions_and_the_turn() {
    let mut table = started(4);
    for points in [30, 50] {
        let seat = active(&table);
        act(&mut table, seat, predict(points)).unwrap();
    }
    let mut restored =
        Table::replay(table.origin(), TableSetup::seeded(5), table.entries()).unwrap();
    assert_eq!(
        restored.bidding().unwrap().predictions(),
        table.bidding().unwrap().predictions()
    );
    assert_eq!(active(&restored), active(&table));
    assert!(restored.board().is_none());
    let seat = active(&restored);
    act(&mut restored, seat, predict(20)).unwrap();
}

#[test]
fn a_bot_predicts_for_a_player_who_left_during_the_predictions() {
    let mut table = started(2);
    // Whoever's turn it is among the two humans goes away.
    let seat = active(&table);
    assert_eq!(table.lobby().seat(seat).unwrap().kind, SeatKind::Human);
    table.disconnect(seat, T0).unwrap();
    let later = T0 + Duration::from_secs(120);
    table
        .replace_expired_disconnections(later, Duration::from_secs(60))
        .expect("a bot takes the seat");
    assert!(table.bidding().unwrap().predictions()[seat].is_some());
}
