//! A Schieber table (US-220): a solo round with the bots, the push and the choice as table actions, no undo of a push,
//! what the snapshot shows while choosing, and the targets of the rule set.

use beelot_game::bot::strategies;
use beelot_game::{Card, Difficulty, SchieberRules, Trump, Variant};
use beelot_server::api::{Viewer, snapshot};
use beelot_server::tables::{Action, Actor, Lobby, Table, TableSetup, local_seats};
use serde_json::Value;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-11-29 12:00 UTC);

fn lobby(seats: Option<&[Option<String>]>, multipliers: bool) -> Lobby {
    let rules = SchieberRules { multipliers };
    Lobby::local(
        local_seats(seats).unwrap(),
        Variant::Schieber,
        true,
        false,
        beelot_game::match_score::default_target_for(Variant::Schieber, rules),
    )
    .with_schieber_rules(rules)
}

fn table(seed: i64, seats: Option<&[Option<String>]>) -> Table {
    Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        lobby(seats, true),
        TableSetup::seeded(seed).with_strategy(strategies::for_difficulty(Difficulty::Relaxed)),
        T0,
    )
}

fn solo(seed: i64) -> Table {
    table(seed, None)
}

/// Four people at one device, so every seat acts through the API.
fn pass_and_play(seed: i64) -> Table {
    let names: Vec<Option<String>> = ["Ana", "Ben", "Cleo", "Dan"]
        .into_iter()
        .map(|name| Some(name.to_owned()))
        .collect();
    table(seed, Some(&names))
}

fn card_action(card: Card) -> Action {
    Action::Card {
        rank: card.rank.label().into(),
        suit: card.suit,
        declare: Some(true),
    }
}

fn view(table: &Table, viewer: Viewer) -> Value {
    serde_json::to_value(snapshot(table, viewer, T0)).unwrap()
}

#[test]
fn a_schieber_table_plays_a_round_with_bots() {
    let mut table = solo(5);
    assert_eq!(table.match_score().unwrap().target(), 2_500);
    for _ in 0..500 {
        if table
            .board()
            .is_some_and(|board| board.round_result().is_some())
        {
            break;
        }
        let action = if let Some(board) = table.board() {
            if board.reviewing_completed_trick() {
                Action::ContinueTrick
            } else {
                card_action(board.legal_cards(board.active_seat())[0])
            }
        } else if table.bidding().unwrap().pushed() {
            Action::Choose {
                trump: Trump::Hearts,
            }
        } else {
            Action::Schieben
        };
        table.apply(Actor::Device, action, T0).unwrap();
    }
    let board = table.board().unwrap();
    let result = board.round_result().expect("the round ends");
    assert!(result.north_south_awarded + result.east_west_awarded >= 157);
    let summary = board.round_summary().unwrap();
    assert!(summary.multiplier.is_some());
    let seen = view(&table, Viewer::Seat(0));
    assert_eq!(seen["table"]["schieberRules"]["multipliers"], true);
    assert!(seen["board"]["roundResult"]["multiplier"].is_number());
}

/// A pass-and-play table whose forehand has not spoken yet.
fn choosing(seed: i64) -> Table {
    pass_and_play(seed)
}

#[test]
fn schieben_then_choose_through_the_api() {
    let mut table = choosing(7);
    let forehand = table.bidding().unwrap().active_seat();
    table.apply(Actor::Device, Action::Schieben, T0).unwrap();
    let bidding = table.bidding().unwrap();
    assert!(bidding.pushed());
    assert_eq!(bidding.active_seat(), (forehand + 2) % 4);
    let refused = table.apply(Actor::Device, Action::Schieben, T0);
    assert!(refused.is_err(), "the partner may not push back");
    table
        .apply(
            Actor::Device,
            Action::Choose {
                trump: Trump::BottomUp,
            },
            T0,
        )
        .unwrap();
    let board = table.board().expect("the play starts");
    assert_eq!(board.trump(), Trump::BottomUp);
    assert!(board.pushed());
    assert_eq!(board.active_seat(), forehand, "forehand leads");
    let seen = view(&table, Viewer::Device);
    assert_eq!(seen["board"]["pushed"], true);
    assert_eq!(seen["board"]["multiplier"], 4);
    assert_eq!(seen["board"]["trump"], "Bottom up");
}

#[test]
fn undo_after_schieben_is_refused_and_the_partner_still_chooses() {
    let mut table = solo(11);
    for seed in 11..80 {
        table = solo(seed);
        if table
            .bidding()
            .is_some_and(|bidding| bidding.active_seat() == 0)
        {
            break;
        }
    }
    assert_eq!(
        table.bidding().unwrap().active_seat(),
        0,
        "the human is forehand"
    );
    table.apply(Actor::Device, Action::Schieben, T0).unwrap();
    assert!(table.apply(Actor::Device, Action::Undo, T0).is_err());
    let board = table.board().expect("the bot partner chose at once");
    assert!(board.pushed());
    assert_eq!(board.declarer(), 2, "the partner chose");
}

#[test]
fn the_snapshot_shows_who_chooses() {
    let mut table = choosing(7);
    let forehand = table.bidding().unwrap().active_seat();
    let mine = view(&table, Viewer::Seat(forehand));
    assert_eq!(
        mine["bidding"]["messageCode"]["code"], "auction-dealt-schieber",
        "{}",
        mine["bidding"]
    );
    assert!(mine["bidding"].get("pushed").is_none());
    table.apply(Actor::Device, Action::Schieben, T0).unwrap();
    let partner = (forehand + 2) % 4;
    let other = view(&table, Viewer::Seat((forehand + 1) % 4));
    assert_eq!(other["bidding"]["pushed"], true);
    assert_eq!(other["bidding"]["messageCode"]["code"], "auction-schieben");
    let names = ["Ana", "Ben", "Cleo", "Dan"];
    assert_eq!(other["bidding"]["activePlayer"], names[partner]);
    assert_eq!(other["bidding"]["hand"].as_array().unwrap().len(), 9);
}

#[test]
fn a_target_outside_the_rule_set_is_refused() {
    let mut lobby = Lobby::private("Ana".into(), None, Variant::Schieber);
    assert_eq!(lobby.target(), 2_500);
    lobby.set_target(0, 3_000).unwrap();
    assert!(lobby.set_target(0, 1_000).is_err());
    lobby
        .set_schieber_rules(0, SchieberRules { multipliers: false })
        .unwrap();
    assert_eq!(
        lobby.target(),
        1_000,
        "3000 is not offered without multipliers"
    );
    lobby.set_target(0, 1_500).unwrap();
    assert!(lobby.set_target(0, 2_500).is_err());
    let mut classic = Lobby::private("Ana".into(), None, Variant::Classic);
    assert!(classic.set_target(0, 2_500).is_err());
}

#[test]
fn bottom_up_is_refused_in_classic() {
    let names: Vec<Option<String>> = ["Ana", "Ben", "Cleo", "Dan"]
        .into_iter()
        .map(|name| Some(name.to_owned()))
        .collect();
    let mut table = Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(Some(&names)).unwrap(),
            Variant::Classic,
            true,
            false,
            1_000,
        ),
        TableSetup::seeded(1),
        T0,
    );
    let choose = Action::Choose {
        trump: Trump::BottomUp,
    };
    assert!(table.apply(Actor::Device, choose, T0).is_err());
    assert!(table.apply(Actor::Device, Action::Schieben, T0).is_err());
    assert!(table.board().is_none());
}
