//! The mistakes of the Relaxed bots (US-240): drawn from the match's style seed, recorded with the move, rebuilt with
//! the table and gone with the round.

use std::sync::Arc;

use beelot_game::bot::mistake::Mistake;
use beelot_game::{Card, Difficulty, Variant};
use beelot_table::seats::{Lobby, local_seats};
use beelot_table::{Action, Actor, Entry, Event, MistakeStep, RecordedMistake, Table, TableSetup};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-12-11 12:00 UTC);

fn solo(variant: Variant, difficulty: Difficulty, setup: TableSetup) -> Table {
    Table::local(
        Uuid::new_v4(),
        difficulty,
        Lobby::local(local_seats(None).unwrap(), variant, true, true, 1_000),
        setup,
        T0,
    )
}

/// Seeded deals and styles, the table's own Relaxed bots.
fn seeded(seed: i64) -> TableSetup {
    TableSetup::seeded(seed).with_style_source(Arc::new(move || seed * 7 + 1))
}

fn act(table: &mut Table, action: Action) {
    let description = format!("{action:?}");
    table
        .apply(Actor::Device, action, T0)
        .unwrap_or_else(|error| panic!("{description} was refused: {error:?}"));
}

fn card_action(card: Card) -> Action {
    Action::Card {
        rank: card.rank.label().into(),
        suit: card.suit,
        declare: None,
    }
}

/// The human takes the upturned suit, then plays its first legal card until the round is over.
fn play_round(table: &mut Table) {
    if table.board().is_none() {
        let suit = table.bidding().unwrap().upturned_card().unwrap().suit;
        act(table, Action::Trump { suit });
    }
    for _ in 0..60 {
        let board = table.board().expect("the auction is over");
        if board.round_result().is_some() {
            return;
        }
        if board.reviewing_completed_trick() {
            act(table, Action::ContinueTrick);
        } else {
            let card = board.legal_cards(board.active_seat())[0];
            act(table, card_action(card));
        }
    }
    panic!("the round did not finish");
}

fn recorded(table: &Table) -> Vec<(usize, Mistake)> {
    table
        .entries()
        .iter()
        .filter_map(|entry| match entry.event {
            Event::CardPlayed {
                seat,
                mistake: Some(mistake),
                ..
            }
            | Event::Called {
                seat,
                mistake: Some(mistake),
                ..
            } => Some((seat, mistake)),
            _ => None,
        })
        .collect()
}

fn played_round(seed: i64) -> Table {
    let mut table = solo(Variant::Classic, Difficulty::Relaxed, seeded(seed));
    play_round(&mut table);
    table
}

#[test]
fn a_relaxed_table_with_a_style_seed_records_mistakes_of_its_bots() {
    let mut found = Vec::new();
    for seed in 0..40 {
        for (seat, mistake) in recorded(&played_round(seed)) {
            assert_ne!(seat, 0, "the human makes no recorded mistake");
            found.push(mistake);
        }
    }
    assert!(found.len() >= 5, "{found:?}");
}

/// The events but the first, which holds the match's random id.
fn moves(table: &Table) -> String {
    format!(
        "{:?}",
        &table
            .entries()
            .iter()
            .map(|entry| &entry.event)
            .collect::<Vec<_>>()[1..]
    )
}

#[test]
fn the_same_seeds_give_the_same_mistakes() {
    for seed in 0..10 {
        assert_eq!(
            moves(&played_round(seed)),
            moves(&played_round(seed)),
            "seed {seed}"
        );
    }
}

#[test]
fn the_round_review_lists_the_recorded_mistakes_with_their_place() {
    let mut checked = 0;
    for seed in 0..40 {
        let table = played_round(seed);
        let input = table.review_input(Actor::Device).unwrap();
        let card_mistakes: Vec<&RecordedMistake> = input
            .mistakes
            .iter()
            .filter(|found| matches!(found.step, MistakeStep::Card { .. }))
            .collect();
        for found in &card_mistakes {
            let MistakeStep::Card { trick, position } = found.step else {
                unreachable!()
            };
            assert_eq!(
                input.tricks[trick][position].seat, found.seat,
                "seed {seed}"
            );
            checked += 1;
        }
        let recorded_count = recorded(&table).len();
        assert_eq!(input.mistakes.len(), recorded_count, "seed {seed}");
    }
    assert!(checked > 0);
}

#[test]
fn a_rebuilt_table_has_the_same_mistakes() {
    for seed in 0..15 {
        let table = played_round(seed);
        let entries: Vec<Entry> = table.entries().to_vec();
        let rebuilt = Table::replay(table.origin(), TableSetup::seeded(seed), &entries).unwrap();
        assert_eq!(rebuilt.mistakes(), table.mistakes(), "seed {seed}");
        assert_eq!(
            rebuilt.review_input(Actor::Device).unwrap().mistakes,
            table.review_input(Actor::Device).unwrap().mistakes
        );
    }
}

#[test]
fn a_table_without_a_style_seed_or_with_the_given_strategy_makes_none() {
    for seed in 0..20 {
        let mut plain = solo(
            Variant::Classic,
            Difficulty::Relaxed,
            TableSetup::seeded(seed),
        );
        play_round(&mut plain);
        assert!(recorded(&plain).is_empty(), "no style seed, seed {seed}");
        assert!(plain.mistakes().is_empty());
    }
}

#[test]
fn a_challenging_table_makes_none() {
    let mut table = solo(Variant::Classic, Difficulty::Challenging, seeded(3));
    let suit = table.bidding().unwrap().upturned_card().unwrap().suit;
    act(&mut table, Action::Trump { suit });
    let card = table.board().unwrap().legal_cards(0)[0];
    act(&mut table, card_action(card));
    assert!(recorded(&table).is_empty());
}

#[test]
fn events_recorded_before_the_field_still_read() {
    let event = Event::CardPlayed {
        seat: 1,
        card: "AS".parse().unwrap(),
        declare: true,
        by_bot: true,
        mistake: None,
    };
    let json = serde_json::to_string(&event).unwrap();
    assert!(!json.contains("mistake"), "{json}");
    assert_eq!(serde_json::from_str::<Event>(&json).unwrap(), event);
    let with = Event::Called {
        seat: 2,
        decision: beelot_game::bidding::AuctionDecision::Pass,
        by_bot: true,
        mistake: Some(Mistake::BidTooHigh),
    };
    let json = serde_json::to_string(&with).unwrap();
    assert!(json.contains("BID_TOO_HIGH"), "{json}");
    assert_eq!(serde_json::from_str::<Event>(&json).unwrap(), with);
}

#[test]
fn a_new_deal_clears_the_mistakes() {
    let seed = (0..40)
        .find(|&seed| !played_round(seed).mistakes().is_empty())
        .expect("some round has a mistake");
    let mut table = played_round(seed);
    assert!(!table.mistakes().is_empty());
    act(&mut table, Action::NextRound);
    assert!(
        table
            .mistakes()
            .iter()
            .all(|found| matches!(found.step, MistakeStep::Bid) || table.board().is_some()),
        "only the new round's mistakes remain"
    );
    let fresh = recorded(&table).len();
    assert!(table.mistakes().len() <= fresh);
}

#[test]
fn taking_a_card_back_drops_the_mistakes_made_after_it() {
    for seed in 0..60 {
        let mut table = solo(Variant::Classic, Difficulty::Relaxed, seeded(seed));
        let suit = table.bidding().unwrap().upturned_card().unwrap().suit;
        act(&mut table, Action::Trump { suit });
        let before = table.mistakes().to_vec();
        let card = table.board().unwrap().legal_cards(0)[0];
        act(&mut table, card_action(card));
        if table.mistakes().len() == before.len() || !table.undo_offered() {
            continue;
        }
        act(&mut table, Action::Undo);
        assert_eq!(table.mistakes(), &before[..], "seed {seed}");
        return;
    }
    panic!("no seed made a bot mistake right after the human's card");
}
