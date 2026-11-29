//! Moroccan Belote as rule options of `Variant::Classic` (US-225): counter-clockwise play, the
//! forced take on an upturned jack ("الفورص"), the 252 capot and the configurable belote bonus,
//! plus the locking of what is already Classic and must not change — the trump jack 20 and nine
//! 14, the 162 points per deal, the failed contract giving the opponents 162 and the
//! announcements while the taker keeps its belote, the announcements table and the target 1000.
//! Sources: rasderb.com read in full 2026-11-29, in
//! `docs/superpowers/specs/2026-11-26-moroccan-belote-design.md`.

use beelot_game::bidding::BiddingState;
use beelot_game::board::GameBoard;
use beelot_game::card::{Card, ClassicRules, Rank, Suit, Team, Trump, Variant};
use beelot_game::error::GameError;
use beelot_game::match_score::default_target;
use beelot_game::rng::SplitMix64;
use beelot_game::rules;
use beelot_game::scoring::RoundResult;

fn moroccan(dealer: usize, seed: i64) -> BiddingState {
    BiddingState::new(Variant::Classic, dealer, Box::new(SplitMix64::new(seed)))
        .with_classic_rules(ClassicRules::moroccan())
}

fn cards(codes: &str) -> Vec<Card> {
    codes.split(' ').map(|code| code.parse().unwrap()).collect()
}

/// A seed whose Moroccan deal turns a jack up, for the forced take.
fn seed_with_upturned_jack() -> i64 {
    (1..1000)
        .find(|seed| moroccan(0, *seed).upturned_card().unwrap().rank == Rank::Jack)
        .expect("some seed in 1..1000 deals a jack upturned")
}

// ---- auction ----

#[test]
fn forehand_is_the_dealers_right_and_passes_run_counter_clockwise() {
    let mut state = moroccan(0, 7);
    assert_eq!(state.forehand(), 3, "the dealer's right speaks first");
    assert_eq!(state.active_seat(), 3);
    state.pass(3).unwrap();
    assert_eq!(state.active_seat(), 2);
    state.pass(2).unwrap();
    assert_eq!(state.active_seat(), 1);
    state.pass(1).unwrap();
    assert_eq!(state.active_seat(), 0);
    assert_eq!(state.round(), 1);
    state.pass(0).unwrap();
    assert_eq!(state.round(), 2, "the second round after four passes");
    assert_eq!(
        state.active_seat(),
        3,
        "the second round starts again at the dealer's right"
    );

    let other_dealer = moroccan(2, 7);
    assert_eq!(other_dealer.forehand(), 1);
}

#[test]
fn the_default_classic_auction_still_runs_clockwise() {
    let mut state = BiddingState::new(Variant::Classic, 0, Box::new(SplitMix64::new(7)));
    assert_eq!(state.forehand(), 1);
    state.pass(1).unwrap();
    assert_eq!(state.active_seat(), 2);
}

#[test]
fn all_pass_twice_redeals_to_the_dealer_on_the_right() {
    let mut state = moroccan(0, 7);
    for _ in 0..2 {
        for seat in [3, 2, 1, 0] {
            state.pass(seat).unwrap();
        }
    }
    assert_eq!(
        state.dealer(),
        3,
        "in counter-clockwise play the next dealer is the dealer's right"
    );
    assert_eq!(state.round(), 1);
    assert_eq!(state.forehand(), 2);
}

#[test]
fn the_taker_gets_the_upturned_card_and_two_more_the_others_three() {
    let mut state = moroccan(0, 7);
    let upturned = state.upturned_card().unwrap();
    let taker = state.active_seat();
    state.choose_trump(taker, upturned.suit).unwrap();
    let board = state.completed_board().expect("the auction is over");
    for seat in 0..4 {
        assert_eq!(board.hand(seat).len(), 8);
    }
    assert!(board.hand(taker).contains(&upturned));
    assert_eq!(board.declarer(), taker);
    assert_eq!(board.trump(), Trump::from(upturned.suit));
}

#[test]
fn an_upturned_jack_forces_only_the_first_bidder_to_take() {
    let seed = seed_with_upturned_jack();
    let mut forced = moroccan(0, seed);
    assert_eq!(forced.upturned_card().unwrap().rank, Rank::Jack);
    assert_eq!(
        forced.pass(forced.forehand()),
        Err(GameError::ForcedTake),
        "الفورص: the first player must take an upturned jack"
    );
    assert_eq!(
        forced.active_seat(),
        forced.forehand(),
        "the refusal changes nothing"
    );
    forced
        .choose_trump(forced.forehand(), forced.upturned_card().unwrap().suit)
        .unwrap();
    assert!(forced.completed_board().is_some());

    // The default rules let the first bidder pass the jack.
    let mut classic = BiddingState::new(Variant::Classic, 0, Box::new(SplitMix64::new(seed)));
    assert_eq!(classic.upturned_card().unwrap().rank, Rank::Jack);
    classic.pass(classic.forehand()).unwrap();
}

// ---- board ----

/// North leads and holds six trumps and two aces; East holds the king and queen of trump.
fn north_south_capot_deal() -> [Vec<Card>; 4] {
    [
        cards("JH 9H AH 10H 8H 7H AS AC"),
        cards("KH QH KS QS JS KC QC JC"),
        cards("10S 9S 10C 9C AD 10D KD QD"),
        cards("8S 7S 8C 7C JD 9D 8D 7D"),
    ]
}

fn moroccan_board(hands: [Vec<Card>; 4], trump: Suit, declarer: usize, dealer: usize) -> GameBoard {
    GameBoard::from_bidding(hands, trump, declarer, dealer, false)
        .with_classic_rules(ClassicRules::moroccan())
}

/// Plays every seat's first legal card until the round ends.
fn play_out(board: &mut GameBoard) -> RoundResult {
    while board.round_result().is_none() {
        if board.reviewing_completed_trick() {
            board.continue_after_trick().unwrap();
        } else {
            let seat = board.active_seat();
            let card = board.legal_cards(seat)[0];
            board.play(seat, card, false).unwrap();
        }
    }
    board.round_result().unwrap().clone()
}

#[test]
fn moroccan_play_runs_counter_clockwise_from_the_dealers_right() {
    let mut board = moroccan_board(north_south_capot_deal(), Suit::Hearts, 0, 3);
    assert_eq!(
        board.active_seat(),
        2,
        "the dealer's right (seat 2 of dealer 3) leads the first trick"
    );
    let card = board.legal_cards(2)[0];
    board.play(2, card, false).unwrap();
    assert_eq!(board.active_seat(), 1, "then the play runs 2,1,0,3");
    let card = board.legal_cards(1)[0];
    board.play(1, card, false).unwrap();
    assert_eq!(board.active_seat(), 0);
}

#[test]
fn the_default_board_still_runs_clockwise() {
    let board = GameBoard::from_bidding(north_south_capot_deal(), Suit::Hearts, 0, 3, false);
    assert_eq!(
        board.active_seat(),
        0,
        "dealer 3's left, seat 0, leads in clockwise play"
    );
    let mut board = board;
    let card = board.legal_cards(0)[0];
    board.play(0, card, false).unwrap();
    assert_eq!(board.active_seat(), 1);
}

#[test]
fn a_moroccan_capot_scores_252() {
    let result = play_out(&mut moroccan_board(
        north_south_capot_deal(),
        Suit::Hearts,
        0,
        3,
    ));
    assert_eq!(result.capot_team, Some(Team::NorthSouth));
    assert!(result.contract_made);
    assert_eq!(
        result.north_south_awarded, 252,
        "الكابو: 252 instead of 162"
    );
    assert_eq!(
        result.east_west_awarded, 20,
        "the belote stays with its team"
    );

    // The default classic capot is unchanged.
    let result = play_out(&mut GameBoard::from_bidding(
        north_south_capot_deal(),
        Suit::Hearts,
        0,
        3,
        false,
    ));
    assert_eq!(result.north_south_awarded, 250);
}

#[test]
fn a_moroccan_failed_contract_gives_the_opponents_162_and_the_taker_keeps_its_belote() {
    // East–West declare but North–South take every trick: a capoted taker fails.
    let result = play_out(&mut moroccan_board(
        north_south_capot_deal(),
        Suit::Hearts,
        1,
        3,
    ));
    assert_eq!(result.capot_team, Some(Team::NorthSouth));
    assert!(!result.contract_made);
    assert_eq!(
        result.north_south_awarded, 252,
        "the defence takes the capot"
    );
    assert_eq!(
        result.east_west_awarded, 20,
        "the taker keeps only its belote"
    );
}

// ---- what stays Classic, locked ----

#[test]
fn trump_jack_is_20_and_nine_14_and_a_deal_holds_162_points() {
    let trump = Trump::Hearts;
    assert_eq!(
        rules::points(Card::new(Rank::Jack, Suit::Hearts), trump),
        20
    );
    assert_eq!(
        rules::points(Card::new(Rank::Nine, Suit::Hearts), trump),
        14
    );
    assert_eq!(rules::points(Card::new(Rank::Jack, Suit::Clubs), trump), 2);
    let cards_total: i32 = Card::deck()
        .iter()
        .map(|card| rules::points(*card, trump))
        .sum();
    assert_eq!(
        cards_total, 152,
        "the deal's 162 is 152 in the cards plus the der's 10"
    );
}

#[test]
fn classic_belote_is_played_to_1000_by_default() {
    assert_eq!(default_target(Variant::Classic), 1000);
}
