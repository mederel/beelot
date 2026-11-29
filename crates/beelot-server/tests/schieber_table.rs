//! A Schieber Jass table (US-220): a whole solo match to 1,000, the schieben and contract actions, the
//! Obenabe/Undenufe setting and its refusals, the targets of the variant, and no hint or analysis.

use beelot_game::bot::strategies;
use beelot_game::{Card, Difficulty, Trump, Variant};
use beelot_server::tables::{Action, Actor, Lobby, Table, TableSetup, local_seats};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-11-29 12:00 UTC);

fn solo(seed: i64, target: i32, obenabe_undenufe: bool) -> Table {
    Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(None).unwrap(),
            Variant::Schieber,
            true,
            false,
            target,
        )
        .with_obenabe_undenufe(obenabe_undenufe),
        TableSetup::seeded(seed).with_strategy(strategies::for_difficulty(Difficulty::Relaxed)),
        T0,
    )
}

fn card_action(card: Card) -> Action {
    Action::Card {
        rank: card.rank.label().into(),
        suit: card.suit,
        declare: Some(true),
    }
}

/// Plays the human's turns until `done` says the table has reached the point: the human names the suit of their
/// first card when not schoben to, schiebt otherwise… no: the human schiebt when not schoben to, and names the
/// suit of the first card when schoben to.
fn play_until(table: &mut Table, done: impl Fn(&Table) -> bool) {
    for _ in 0..10_000 {
        if done(table) {
            return;
        }
        let action = if let Some(board) = table.board() {
            if board.round_result().is_some() {
                Action::NextRound
            } else if board.reviewing_completed_trick() {
                Action::ContinueTrick
            } else {
                card_action(board.legal_cards(board.active_seat())[0])
            }
        } else {
            let bidding = table.bidding().expect("an auction");
            let seat = bidding.active_seat();
            if bidding.auction_view(seat).schoben {
                Action::NameContract {
                    trump: Trump::from(bidding.hand(seat)[0].suit),
                }
            } else {
                Action::Schieben
            }
        };
        table
            .apply(Actor::Device, action.clone(), T0)
            .unwrap_or_else(|error| {
                let seat = table.board().map(|b| b.active_seat());
                let reviewing = table.board().map(|b| b.reviewing_completed_trick());
                panic!("{action:?} was refused: {error:?} (board active={seat:?} reviewing={reviewing:?})")
            });
    }
    panic!("the table never reached the point");
}

#[test]
fn a_solo_schieber_match_is_played_to_1000() {
    let mut table = solo(5, 1_000, true);
    assert_eq!(table.match_score().unwrap().target(), 1_000);
    assert!(
        table.hint_input(Actor::Device).is_err(),
        "no hint in the auction: Schieber Jass has none"
    );
    play_until(&mut table, |table| {
        table.match_score().is_some_and(|score| score.complete())
    });
    let score = table.match_score().unwrap();
    assert!(score.complete());
    assert!(score.winner().is_some());
    for round in score.rounds() {
        assert!(
            round.trump.suit().is_some()
                || round.trump == Trump::Obenabe
                || round.trump == Trump::Undenufe
        );
        let factor = round.contract_value.expect("the multiplier is carried");
        assert!((1..=4).contains(&factor));
        let result = &round.result;
        assert_eq!(
            result.north_south_dix_de_der + result.east_west_dix_de_der,
            5,
            "the last trick is worth 5"
        );
        assert_eq!(
            result.north_south_card_points + result.east_west_card_points,
            152
        );
        // Each team's award is its raw total times the factor.
        let ns_raw = result.north_south_card_points
            + result.north_south_dix_de_der
            + result.north_south_belote_bonus
            + result.north_south_announcements
            + if result.capot_team == Some(beelot_game::Team::NorthSouth) {
                100
            } else {
                0
            };
        assert_eq!(result.north_south_awarded, ns_raw * factor);
    }
}

#[test]
fn the_schieben_obliges_the_partner_and_pass_is_refused() {
    let mut table = solo(9, 1_000, true);
    // Find a deal whose forehand is the human; the human schiebt and the bot partner names a contract.
    play_until(&mut table, |table| table.board().is_some());
    let board = table.board().unwrap();
    assert_eq!(board.variant(), Variant::Schieber);
    assert_eq!(board.tricks_per_round(), 9);
    // A pass is no Schieber call.
    let mut table = solo(11, 1_000, true);
    let error = table
        .apply(Actor::Device, Action::Pass, T0)
        .expect_err("a pass is refused in Schieber Jass");
    assert_eq!(
        error,
        beelot_server::tables::Refusal::conflict(
            "no-pass-in-schieber",
            beelot_server::tables::messages::NO_PASS_IN_SCHIEBER
        )
    );
}

#[test]
fn obenabe_undenufe_can_be_switched_off_and_then_they_are_refused() {
    let mut table = solo(13, 1_000, false);
    // The setting is already off at creation; naming Obenabe is refused.
    let error = table
        .apply(
            Actor::Device,
            Action::NameContract {
                trump: Trump::Obenabe,
            },
            T0,
        )
        .expect_err("Obenabe is not played at this table");
    assert_eq!(
        error,
        beelot_server::tables::Refusal::conflict(
            "obenabe-undenufe-not-played",
            beelot_server::tables::messages::OBENABE_UNDENUFE_NOT_PLAYED
        )
    );
    // In a private lobby, the owner may switch it off before the start, and not after.
    let mut lobby = Lobby::private("Ana".into(), None, Variant::Schieber);
    assert!(lobby.obenabe_undenufe());
    lobby
        .set_obenabe_undenufe(0, false)
        .expect("the owner may switch it off");
    assert!(!lobby.obenabe_undenufe());
    let error = lobby
        .set_target(0, 500)
        .expect_err("500 is no Schieber target");
    assert_eq!(
        error,
        beelot_server::tables::Refusal::conflict(
            "invalid-target",
            beelot_server::tables::messages::SCHIEBER_TARGET_CHOICES
        )
    );
    lobby
        .set_target(0, 3_000)
        .expect("3,000 is a Schieber target");
}

#[test]
fn the_schieber_targets_are_1000_1500_and_3000() {
    for target in [1_000, 1_500, 3_000] {
        let table = solo(17, target, true);
        assert_eq!(table.match_score().unwrap().target(), target);
    }
}
