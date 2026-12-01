//! Pilotta and Vida (US-217): bids of tens of points in a suit, the double and its ladder, declarations of which a tie
//! cancels, the rounding to tens, the score, the reverse capot, and the bots.

use beelot_game::bidding::{AuctionDecision, BiddingState, CallType};
use beelot_game::board::{GameBoard, PilottaContract};
use beelot_game::bot::rule_based::RuleBasedStrategy;
use beelot_game::bot::turns::{play_turn, take_auction_turn};
use beelot_game::match_score::{MatchScore, default_target, targets};
use beelot_game::rng::SplitMix64;
use beelot_game::rules::Trumping;
use beelot_game::scoring::{RoundSummary, Totals, pilotta_multiplier, pilotta_tens, score};
use beelot_game::{Card, GameError, PilottaRules, Suit, Team, Trump, Variant};

fn auction(seed: i64) -> BiddingState {
    BiddingState::new(Variant::Pilotta, 3, Box::new(SplitMix64::new(seed))).with_announcements(true)
}

fn vida(seed: i64) -> BiddingState {
    auction(seed).with_pilotta_rules(PilottaRules::Vida)
}

fn cards(codes: &str) -> Vec<Card> {
    codes
        .split_whitespace()
        .map(|code| code.parse().unwrap())
        .collect()
}

#[test]
fn eight_cards_are_dealt_in_three_packets_and_the_player_after_the_dealer_speaks() {
    let state = auction(1);
    assert!((0..4).all(|seat| state.hand(seat).len() == 8));
    assert!(state.upturned_card().is_none());
    let sizes: Vec<usize> = state
        .deal_summary()
        .packets
        .iter()
        .map(|packet| packet.cards)
        .collect();
    assert_eq!(sizes, [3, 3, 3, 3, 2, 2, 2, 2, 3, 3, 3, 3]);
    assert_eq!(state.active_seat(), 0);
}

#[test]
fn a_bid_is_8_to_25_tens_in_a_suit_and_must_be_higher() {
    let mut state = auction(2);
    assert_eq!(state.bid(0, 7, Trump::Hearts), Err(GameError::InvalidBid));
    assert_eq!(state.bid(0, 80, Trump::Hearts), Err(GameError::InvalidBid));
    assert_eq!(state.bid(0, 26, Trump::Hearts), Err(GameError::InvalidBid));
    assert_eq!(state.bid(0, 8, Trump::NoTrumps), Err(GameError::InvalidBid));
    assert_eq!(
        state.bid(0, 8, Trump::AllTrumps),
        Err(GameError::InvalidBid)
    );
    state.bid(0, 8, Trump::Hearts).unwrap();
    assert_eq!(state.bid(1, 8, Trump::Spades), Err(GameError::BidTooLow));
    state.bid(1, 9, Trump::Spades).unwrap();
    // A player may raise their partner.
    state.bid(2, 10, Trump::Hearts).unwrap();
    state.bid(3, 25, Trump::Clubs).unwrap();
    for seat in 0..3 {
        state.pass(seat).unwrap();
    }
    let board = state
        .completed_board()
        .expect("three passes end the auction");
    assert_eq!(board.contract_value(), 25);
    assert_eq!(board.trump(), Trump::Clubs);
    assert_eq!(board.declarer(), 3);
    assert_eq!(board.doublings(), 0);
    assert_eq!(board.trumping(), Trumping::Pilotta);
}

#[test]
fn a_player_who_passed_may_bid_later_and_four_passes_redeal() {
    let mut state = auction(3);
    state.pass(0).unwrap();
    state.bid(1, 8, Trump::Clubs).unwrap();
    state.pass(2).unwrap();
    state.pass(3).unwrap();
    state.bid(0, 9, Trump::Diamonds).unwrap();
    assert!(state.completed_board().is_none());

    let mut state = auction(4);
    for seat in 0..4 {
        state.pass(seat).unwrap();
    }
    assert_eq!(state.deals(), 2);
    assert_eq!(state.dealer(), 0);
    assert_eq!(state.active_seat(), 1);
}

#[test]
fn a_double_closes_the_bidding_and_a_redouble_ends_the_pilotta_auction() {
    let mut state = auction(5);
    state.bid(0, 10, Trump::Hearts).unwrap();
    assert_eq!(state.recontra(1), Err(GameError::RecontraNotAllowed));
    assert!(state.can_coinche(1));
    state.coinche(1).unwrap();
    assert_eq!(state.doublings(), 1);
    assert_eq!(state.active_seat(), 2);
    assert_eq!(
        state.bid(2, 11, Trump::Hearts),
        Err(GameError::BiddingClosed)
    );
    assert!(state.can_recontra(2));
    state.recontra(2).unwrap();
    let board = state
        .completed_board()
        .expect("Pilotta stops at the redouble");
    assert_eq!(board.doublings(), 2);
    assert!(board.coinched());
    assert!(board.recontra());
}

#[test]
fn the_bidding_team_may_pass_the_double() {
    let mut state = auction(6);
    state.pass(0).unwrap();
    state.bid(1, 12, Trump::Spades).unwrap();
    state.coinche(2).unwrap();
    state.pass(3).unwrap();
    assert_eq!(
        state.active_seat(),
        1,
        "the defender between them is skipped"
    );
    state.pass(1).unwrap();
    let board = state.completed_board().expect("two passes end the auction");
    assert_eq!(board.doublings(), 1);
}

#[test]
fn only_an_opponent_may_double() {
    let mut state = auction(7);
    assert_eq!(state.coinche(0), Err(GameError::CoincheNotAllowed));
    state.bid(0, 8, Trump::Clubs).unwrap();
    state.pass(1).unwrap();
    assert_eq!(state.coinche(2), Err(GameError::CoincheNotAllowed));
    state.apply(2, AuctionDecision::Pass).unwrap();
    state.apply(3, AuctionDecision::Coinche).unwrap();
    state.apply(0, AuctionDecision::Recontra).unwrap();
    assert!(state.completed_board().is_some());
}

#[test]
fn the_vida_ladder_climbs_four_steps_answered_by_each_team_in_turn() {
    let mut state = vida(8);
    state.bid(0, 9, Trump::Diamonds).unwrap();
    state.coinche(1).unwrap(); // βίδα
    state.recontra(2).unwrap(); // κόντρα βίδα, by the bidding team
    assert!(
        state.completed_board().is_none(),
        "Vida goes on after the redouble"
    );
    assert_eq!(state.doublings(), 2);
    assert_eq!(state.active_seat(), 3);
    assert!(state.can_recontra(3), "the defence answers the redouble");
    state.recontra(3).unwrap(); // τρίτη βίδα
    assert_eq!(state.active_seat(), 0);
    assert!(state.can_recontra(0), "the bidding team answers the third");
    state.recontra(0).unwrap(); // τέταρτη βίδα
    let board = state
        .completed_board()
        .expect("the fourth step ends the auction");
    assert_eq!(board.doublings(), 4);
    let steps = state
        .auction()
        .iter()
        .filter(|call| call.r#type == CallType::Recontra)
        .count();
    assert_eq!(steps, 3);
}

#[test]
fn the_defence_may_pass_a_vida_redouble() {
    let mut state = vida(9);
    state.bid(0, 9, Trump::Diamonds).unwrap();
    state.coinche(1).unwrap();
    state.recontra(2).unwrap();
    assert_eq!(state.recontra(0), Err(GameError::NotYourTurn));
    state.pass(3).unwrap();
    assert_eq!(state.active_seat(), 1);
    assert!(!state.can_recontra(0));
    state.pass(1).unwrap();
    assert_eq!(state.completed_board().unwrap().doublings(), 2);
}

#[test]
fn a_player_who_cannot_follow_trumps_and_overtrumps_even_over_a_winning_partner() {
    use beelot_game::rules::legal_cards_with;
    // Spades led by East, North (the partner of South) trumped with the 9; South has no spade.
    let trick = cards("7S 9H");
    let hand = cards("JH 8H AC");
    assert_eq!(
        legal_cards_with(&hand, &trick, Trump::Hearts, Trumping::Pilotta),
        cards("JH")
    );
    // Holding no higher trump, South must still play a lower one.
    let hand = cards("8H AC");
    assert_eq!(
        legal_cards_with(&hand, &trick, Trump::Hearts, Trumping::Pilotta),
        cards("8H")
    );
    // On a trump lead, a higher trump if possible.
    let trick = cards("10H");
    let hand = cards("7H AH AC");
    assert_eq!(
        legal_cards_with(&hand, &trick, Trump::Hearts, Trumping::Pilotta),
        cards("AH")
    );
}

#[test]
fn cards_round_to_tens_and_a_six_goes_to_the_jack_of_trumps() {
    assert_eq!(pilotta_tens(81, false), (8, 8));
    assert_eq!(pilotta_tens(85, false), (8, 8));
    assert_eq!(pilotta_tens(87, false), (9, 7));
    assert_eq!(pilotta_tens(86, true), (9, 7));
    assert_eq!(pilotta_tens(86, false), (8, 8));
    assert_eq!(pilotta_tens(76, false), (7, 9));
    assert_eq!(pilotta_tens(162, true), (16, 0));
    assert_eq!(pilotta_tens(0, false), (0, 16));
}

#[test]
fn the_double_multiplies_by_two_four_six_and_eight() {
    assert_eq!([0, 1, 2, 3, 4].map(pilotta_multiplier), [1, 2, 4, 6, 8]);
}

/// North–South bid `bid` in hearts with `ns_cards` card points and `ns_tricks` tricks (the last one when they have any).
fn totals(bid: i32, ns_cards: i32, ns_tricks: i32) -> Totals {
    let ns_dix = if ns_tricks > 0 { 10 } else { 0 };
    Totals {
        variant: Variant::Pilotta,
        north_south_declares: true,
        contract_value: bid,
        coinched: false,
        recontra: false,
        no_trumps: false,
        doublings: 0,
        north_south_jack_of_trumps: false,
        north_south_card_points: ns_cards,
        east_west_card_points: 152 - ns_cards,
        north_south_dix_de_der: ns_dix,
        east_west_dix_de_der: 10 - ns_dix,
        north_south_belote: 0,
        east_west_belote: 0,
        north_south_tricks: ns_tricks,
        north_south_announcements: 0,
        east_west_announcements: 0,
        capot_points: beelot_game::scoring::default_capot_points(),
    }
}

#[test]
fn a_made_bid_scores_the_bid_and_each_team_its_cards_in_tens() {
    // 97 + 10 = 107 for North–South (11), 55 for East–West (5).
    let mut t = totals(10, 97, 5);
    t.north_south_announcements = 20;
    t.east_west_belote = 20;
    let result = score(&t, &[]);
    assert!(result.contract_made);
    assert_eq!(result.north_south_awarded, 10 + 11 + 2);
    assert_eq!(result.east_west_awarded, 5 + 2);
    assert_eq!(result.north_south_bid, 10);
}

#[test]
fn a_bid_must_be_reached_and_the_defence_beaten_before_rounding() {
    // 80 exactly against 82: failed, though the bid is reached.
    let result = score(&totals(8, 70, 4), &[]);
    assert!(!result.contract_made);
    // 82 against 80: made.
    let result = score(&totals(8, 72, 4), &[]);
    assert!(result.contract_made);
    // 99 for a bid of 10: failed, though it rounds to 10.
    let result = score(&totals(10, 89, 4), &[]);
    assert!(!result.contract_made);
    // Pilotta and the declarations count for both sides.
    let mut t = totals(10, 89, 4);
    t.north_south_belote = 20;
    assert!(score(&t, &[]).contract_made);
    t.east_west_announcements = 100;
    assert!(!score(&t, &[]).contract_made, "119 against 162");
}

#[test]
fn a_failed_bid_gives_the_defence_the_bid_the_cards_and_every_declaration() {
    // 90 + 10 + 20 + 20 = 140 does not reach 150.
    let mut t = totals(15, 90, 4);
    t.north_south_announcements = 20;
    t.north_south_belote = 20;
    let result = score(&t, &[]);
    assert!(!result.contract_made);
    assert_eq!(result.north_south_awarded, 2, "Pilotta stays with its team");
    assert_eq!(result.east_west_awarded, 15 + 16 + 2);
    assert_eq!(result.east_west_bid, 15);
    assert_eq!(result.north_south_bid, 0);
}

#[test]
fn a_doubled_deal_pays_the_winner_everything_and_the_loser_nothing() {
    let mut t = totals(10, 97, 5);
    t.doublings = 1;
    t.coinched = true;
    t.east_west_announcements = 20;
    t.east_west_belote = 20;
    // 107 against 55 + 20 + 20 = 95: made.
    let result = score(&t, &[]);
    assert!(result.contract_made);
    assert_eq!(result.north_south_awarded, 20 + 16 + 2 + 2);
    assert_eq!(result.east_west_awarded, 0);
    assert_eq!(result.north_south_bid, 20);
    // Vida's fourth step, failed: eight times the bid to the defence.
    let mut t = totals(14, 97, 5);
    t.doublings = 4;
    t.coinched = true;
    t.recontra = true;
    let result = score(&t, &[]);
    assert!(!result.contract_made);
    assert_eq!(result.east_west_awarded, 14 * 8 + 16);
    assert_eq!(result.north_south_awarded, 0);
}

#[test]
fn a_capot_counts_25_for_the_cards() {
    let result = score(&totals(16, 152, 8), &[]);
    assert!(result.contract_made, "250 for every trick");
    assert_eq!(result.capot_team, Some(Team::NorthSouth));
    assert_eq!(result.north_south_awarded, 16 + 25);
    assert_eq!(result.east_west_awarded, 0);
}

#[test]
fn a_defence_taking_every_trick_fails_the_bid_and_wins_the_match() {
    let result = score(&totals(8, 0, 0), &[]);
    assert!(!result.contract_made);
    assert_eq!(result.capot_team, Some(Team::EastWest));
    assert_eq!(result.east_west_awarded, 8 + 25);
    let mut score = MatchScore::to(351).unwrap();
    let ends = score.record_summary(RoundSummary {
        declaring_team: Team::NorthSouth,
        trump: Trump::Hearts,
        contract_value: Some(8),
        coinched: false,
        recontra: false,
        doublings: 0,
        ends_match: true,
        multiplier: None,
        pushed: false,
        coiffeur: None,
        differenzler: None,
        result,
    });
    assert!(ends);
    assert_eq!(score.winner(), Some(Team::EastWest));
    assert!(score.east_west() < 351);
}

#[test]
fn the_board_marks_a_reverse_capot_as_ending_the_match() {
    // East holds every spade, the trumps: whatever is played, East–West take every trick.
    let hands = [
        cards("7C 8C 9C 7D 8D 9D 7H 8H"),
        cards("JS 9S AS 10S KS QS 8S 7S"),
        cards("10C 10D QC QD KC KD 9H 10H"),
        cards("AC AD AH JC JD JH KH QH"),
    ];
    let mut board = GameBoard::from_pilotta(
        hands,
        PilottaContract {
            trump: Suit::Spades,
            declarer: 0,
            bid: 8,
            doublings: 0,
        },
        3,
        false,
    );
    while board.round_result().is_none() {
        if board.reviewing_completed_trick() {
            board.continue_after_trick().unwrap();
            continue;
        }
        let seat = board.active_seat();
        let card = board.legal_cards(seat)[0];
        board.play(seat, card, false).unwrap();
    }
    let summary = board.round_summary().unwrap();
    assert_eq!(summary.result.capot_team, Some(Team::EastWest));
    assert!(summary.ends_match);
    assert_eq!(summary.contract_value, Some(8));
}

#[test]
fn the_match_is_played_in_tens_to_351_by_default() {
    assert_eq!(default_target(Variant::Pilotta), 351);
    assert_eq!(
        targets(Variant::Pilotta),
        [101, 151, 201, 251, 301, 351, 401]
    );
    assert!(MatchScore::to(251).is_some());
    assert!(MatchScore::to(401).is_some());
    assert_eq!(MatchScore::for_variant(Variant::Pilotta).target(), 351);
}

#[test]
fn bots_bid_legally_and_play_whole_rounds_in_both_rule_sets() {
    let strategy = RuleBasedStrategy::default();
    for rules in [PilottaRules::Pilotta, PilottaRules::Vida] {
        let mut bids = 0;
        let mut failed = 0;
        for seed in 0..60 {
            let mut state = auction(seed).with_pilotta_rules(rules);
            while state.completed_board().is_none() {
                take_auction_turn(&mut state, &strategy).expect("a legal call");
                if state
                    .auction()
                    .last()
                    .is_some_and(|call| call.r#type == CallType::Bid)
                {
                    bids += 1;
                }
                if state.deals() > 10 {
                    break;
                }
            }
            let Some(mut board) = state.into_board() else {
                continue;
            };
            assert!((8..=25).contains(&board.contract_value()));
            assert!(board.doublings() <= rules.max_doublings());
            while board.round_result().is_none() {
                if board.reviewing_completed_trick() {
                    board.continue_after_trick().unwrap();
                    continue;
                }
                play_turn(&mut board, &strategy).expect("a legal card");
            }
            let result = board.round_result().unwrap();
            let total = result.north_south_awarded + result.east_west_awarded;
            assert!(total >= 16, "a deal pays at least the cards: {result:?}");
            failed += u32::from(!result.contract_made);
        }
        assert!(bids > 0, "the bots bid sometimes");
        assert!(failed > 0, "some bids fail");
    }
}

mod declarations {
    use beelot_game::announcements::{Declared, best_seat_for, find_for};
    use beelot_game::{Trump, Variant};

    use super::cards;

    fn declared(seat: usize, hand: &str, trump: Trump) -> Declared {
        Declared {
            seat,
            announcements: find_for(Variant::Pilotta, &cards(hand), trump),
        }
    }

    #[test]
    fn values_are_belotes() {
        let value = |hand: &str| find_for(Variant::Pilotta, &cards(hand), Trump::Hearts)[0].value;
        assert_eq!(value("JC JD JH JS"), 200);
        assert_eq!(value("9C 9D 9H 9S"), 150);
        assert_eq!(value("AC AD AH AS"), 100);
        assert_eq!(value("7S 8S 9S"), 20);
        assert_eq!(value("7S 8S 9S 10S"), 50);
        assert_eq!(value("7S 8S 9S 10S JS"), 100);
        assert!(find_for(Variant::Pilotta, &cards("8C 8D 8H 8S"), Trump::Hearts).is_empty());
    }

    #[test]
    fn equal_declarations_outside_trumps_cancel() {
        let found = [
            declared(0, "9C 10C JC QC KC", Trump::Hearts),
            declared(1, "9D 10D JD QD KD", Trump::Hearts),
        ];
        assert_eq!(best_seat_for(Variant::Pilotta, &found, Trump::Hearts), None);
        // Contrée gives it to the first to declare.
        assert_eq!(
            best_seat_for(Variant::Contree, &found, Trump::Hearts),
            Some(0)
        );
    }

    #[test]
    fn a_tie_is_broken_by_the_trump_suit() {
        let found = [
            declared(0, "9C 10C JC", Trump::Hearts),
            declared(1, "9H 10H JH", Trump::Hearts),
        ];
        assert_eq!(
            best_seat_for(Variant::Pilotta, &found, Trump::Hearts),
            Some(1)
        );
    }

    #[test]
    fn partners_tied_with_each_other_still_score() {
        let found = [
            declared(0, "9C 10C JC", Trump::Hearts),
            declared(2, "9D 10D JD", Trump::Hearts),
            declared(1, "7S 8S 9S", Trump::Hearts),
        ];
        assert_eq!(
            best_seat_for(Variant::Pilotta, &found, Trump::Hearts),
            Some(0)
        );
    }

    #[test]
    fn a_higher_top_card_and_a_longer_sequence_win() {
        let found = [
            declared(0, "7C 8C 9C", Trump::Hearts),
            declared(1, "QD KD AD", Trump::Hearts),
        ];
        assert_eq!(
            best_seat_for(Variant::Pilotta, &found, Trump::Hearts),
            Some(1)
        );
        let found = [
            declared(0, "10C JC QC KC AC", Trump::Hearts),
            declared(1, "7D 8D 9D 10D JD QD", Trump::Hearts),
        ];
        assert_eq!(
            best_seat_for(Variant::Pilotta, &found, Trump::Hearts),
            Some(1)
        );
        // Four of a kind beat a sequence of the same value.
        let found = [
            declared(0, "10C JC QC KC AC", Trump::Hearts),
            declared(1, "QS QD QH QC", Trump::Hearts),
        ];
        assert_eq!(
            best_seat_for(Variant::Pilotta, &found, Trump::Hearts),
            Some(1)
        );
    }
}

mod fixture {
    use std::fs;
    use std::path::Path;

    use beelot_game::bot::BotStrategy;
    use beelot_game::bot::rule_based::RuleBasedStrategy;

    use super::*;

    const FILE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/deals-pilotta.jsonl"
    );

    fn deal(seed: i64, rules: &str) -> BiddingState {
        let rules = if rules == "VIDA" {
            PilottaRules::Vida
        } else {
            PilottaRules::Pilotta
        };
        auction(seed).with_pilotta_rules(rules)
    }

    /// Plays seeded deals with the rule-based bots and writes them in the fixtures' format.
    /// Run with `cargo test -p beelot-game --test pilotta -- --ignored record`.
    #[test]
    #[ignore = "records the fixture"]
    fn record() {
        let strategy = RuleBasedStrategy::default();
        let mut lines = Vec::new();
        for (seed, rules) in [(11_i64, "PILOTTA"), (23, "PILOTTA"), (37, "VIDA")] {
            let mut state = deal(seed, rules);
            let mut steps = Vec::new();
            while state.completed_board().is_none() {
                let seat = state.active_seat();
                let view = state.auction_view(seat);
                let decision = strategy.decide_auction(&view);
                steps.push(serde_json::json!({"auction": {"seat": seat, "view": view, "decision": decision}}));
                state.apply(seat, decision).unwrap();
            }
            let mut board = state.into_board().unwrap();
            while board.round_result().is_none() {
                if board.reviewing_completed_trick() {
                    board.continue_after_trick().unwrap();
                    steps.push(serde_json::json!({"continue": {}}));
                    continue;
                }
                let seat = board.active_seat();
                let view = board.play_view(seat);
                let card = strategy.choose_card(&view);
                steps.push(serde_json::json!({"play": {"seat": seat, "view": view, "card": card}}));
                board.play(seat, card, true).unwrap();
            }
            lines.push(
                serde_json::json!({
                    "seed": seed, "variant": "PILOTTA", "pilottaRules": rules, "announcements": true,
                    "allTrumps": false, "dealer": 3, "northSouth": "current", "eastWest": "current",
                    "steps": steps, "result": board.round_result(),
                })
                .to_string(),
            );
        }
        fs::write(FILE, lines.join("\n") + "\n").unwrap();
    }

    /// Every recorded decision is what the bots decide now, and legal; the deal replays to the recorded result.
    #[test]
    fn the_recorded_deals_replay() {
        let text = fs::read_to_string(Path::new(FILE)).expect("fixtures/deals-pilotta.jsonl");
        let strategy = RuleBasedStrategy::default();
        let mut decisions = 0;
        for line in text.lines() {
            let recorded: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(recorded["variant"], "PILOTTA");
            let mut state = deal(
                recorded["seed"].as_i64().unwrap(),
                recorded["pilottaRules"].as_str().unwrap(),
            );
            let mut board = None;
            for step in recorded["steps"].as_array().unwrap() {
                if let Some(auction) = step.get("auction") {
                    let view = serde_json::from_value(auction["view"].clone()).unwrap();
                    let decision = serde_json::from_value(auction["decision"].clone()).unwrap();
                    assert_eq!(strategy.decide_auction(&view), decision);
                    let seat = auction["seat"].as_u64().unwrap() as usize;
                    state.apply(seat, decision).unwrap();
                    decisions += 1;
                } else if let Some(play) = step.get("play") {
                    let board = board.get_or_insert_with(|| {
                        state
                            .completed_board()
                            .expect("the auction is over")
                            .clone()
                    });
                    let view: beelot_game::board::PlayView =
                        serde_json::from_value(play["view"].clone()).unwrap();
                    let card: Card = serde_json::from_value(play["card"].clone()).unwrap();
                    assert!(view.legal_cards.contains(&card));
                    assert_eq!(strategy.choose_card(&view), card);
                    let seat = play["seat"].as_u64().unwrap() as usize;
                    board.play(seat, card, true).unwrap();
                    decisions += 1;
                } else if let Some(board) = board.as_mut() {
                    board.continue_after_trick().unwrap();
                }
            }
            let result = serde_json::to_value(board.unwrap().round_result()).unwrap();
            assert_eq!(result, recorded["result"]);
        }
        assert!(decisions > 60);
    }
}
