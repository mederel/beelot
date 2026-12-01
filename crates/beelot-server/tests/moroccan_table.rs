//! A Moroccan Belote table (US-225): a solo Classic table with the Moroccan rule options deals
//! counter-clockwise (the dealer's right speaks first and leads), plays to 1000, and every deal of
//! the match carries the options; a classic table is unchanged.

use beelot_game::bot::strategies;
use beelot_game::scoring::RoundResult;
use beelot_game::{Card, ClassicRules, Difficulty, Direction, Suit, Variant};
use beelot_server::tables::{Action, Actor, Lobby, Outcome, Table, TableSetup, local_seats};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-11-29 12:00 UTC);

fn moroccan_solo(seed: i64) -> Table {
    Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(None).unwrap(),
            Variant::Classic,
            true,
            true,
            1_000,
        )
        .with_classic_rules(ClassicRules::moroccan()),
        TableSetup::seeded(seed).with_strategy(strategies::for_difficulty(Difficulty::Relaxed)),
        T0,
    )
}

fn classic_solo(seed: i64) -> Table {
    Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(None).unwrap(),
            Variant::Classic,
            true,
            true,
            1_000,
        ),
        TableSetup::seeded(seed).with_strategy(strategies::for_difficulty(Difficulty::Relaxed)),
        T0,
    )
}

fn act(table: &mut Table, actor: Actor, action: Action) -> Outcome {
    let description = format!("{action:?}");
    table
        .apply(actor, action, T0)
        .unwrap_or_else(|error| panic!("{description} was refused: {error:?}"))
}

fn card_action(card: Card) -> Action {
    Action::Card {
        rank: card.rank.label().into(),
        suit: card.suit,
        declare: None,
    }
}

/// Takes the upturned suit in round 1, another one in round 2, until the auction ends.
fn finish_auction(table: &mut Table, actor: Actor) {
    for guard in 0.. {
        assert!(guard <= 20, "the auction did not complete");
        if table.board().is_some() {
            return;
        }
        let bidding = table.bidding().unwrap();
        let upturned = bidding.upturned_card().unwrap().suit;
        let suit = if bidding.round() == 1 {
            upturned
        } else if upturned == Suit::Clubs {
            Suit::Spades
        } else {
            Suit::Clubs
        };
        act(table, actor, Action::Trump { suit });
    }
}

/// Plays the human's first legal card, or collects a completed trick, until the round ends.
fn play_round(table: &mut Table, actor: Actor) -> RoundResult {
    for guard in 0.. {
        assert!(guard <= 40, "the round did not finish");
        let board = table.board().expect("the auction is over");
        if let Some(result) = board.round_result() {
            return result.clone();
        }
        if board.reviewing_completed_trick() {
            act(table, actor, Action::ContinueTrick);
        } else {
            let seat = board.active_seat();
            let card = board.legal_cards(seat)[0];
            act(table, actor, card_action(card));
        }
    }
    unreachable!()
}

#[test]
fn a_moroccan_table_deals_counter_clockwise_and_plays_to_1000() {
    let mut table = moroccan_solo(5);
    assert_eq!(table.match_score().unwrap().target(), 1_000);
    assert_eq!(
        table.bidding().unwrap().classic_rules(),
        ClassicRules::moroccan()
    );
    assert_eq!(
        table.bidding().unwrap().forehand(),
        Direction::CounterClockwise.next(table.bidding().unwrap().dealer(), 4),
        "the dealer's right speaks first"
    );
    finish_auction(&mut table, Actor::Device);
    let board = table.board().unwrap();
    assert_eq!(board.classic_rules(), ClassicRules::moroccan());
    assert_eq!(
        board.active_seat(),
        Direction::CounterClockwise.next(board.dealer(), 4),
        "the dealer's right leads the first trick"
    );
    // Play two full rounds: the options reach the deals after the first too.
    for _ in 0..2 {
        play_round(&mut table, Actor::Device);
        act(&mut table, Actor::Device, Action::NextRound);
        assert_eq!(
            table.bidding().unwrap().classic_rules(),
            ClassicRules::moroccan()
        );
        finish_auction(&mut table, Actor::Device);
        assert_eq!(
            table.board().unwrap().classic_rules(),
            ClassicRules::moroccan()
        );
    }
}

#[test]
fn a_solo_moroccan_match_is_played_to_the_end() {
    let mut table = moroccan_solo(11);
    for round in 1.. {
        assert!(round <= 20, "the match did not end after 20 rounds");
        if round > 1 {
            act(&mut table, Actor::Device, Action::NextRound);
        }
        finish_auction(&mut table, Actor::Device);
        play_round(&mut table, Actor::Device);
        if table.match_score().unwrap().complete() {
            let score = table.match_score().unwrap();
            assert!(score.north_south().max(score.east_west()) >= 1_000);
            return;
        }
    }
    unreachable!()
}

#[test]
fn a_classic_table_is_unchanged() {
    let mut table = classic_solo(5);
    assert_eq!(
        table.bidding().unwrap().classic_rules(),
        ClassicRules::default()
    );
    assert_eq!(
        table.bidding().unwrap().forehand(),
        (table.bidding().unwrap().dealer() + 1) % 4
    );
    finish_auction(&mut table, Actor::Device);
    assert_eq!(
        table.board().unwrap().classic_rules(),
        ClassicRules::default()
    );
    assert_eq!(
        table.board().unwrap().active_seat(),
        (table.board().unwrap().dealer() + 1) % 4
    );
}
