//! Differenzler (US-222): the deal, the predictions, the play, the scoring and the bots.

use beelot_game::bidding::{AuctionDecision, BiddingState};
use beelot_game::board::GameBoard;
use beelot_game::card::{DeckKind, Trump, Variant};
use beelot_game::deck::Gathering;
use beelot_game::match_score::MatchScore;
use beelot_game::rules::{self, Ranking, Trumping};
use beelot_game::{Card, GameError, RandomSource, SplitMix64};

pub fn dealt(players: usize, dealer: usize, seed: i64) -> BiddingState {
    BiddingState::differenzler(dealer, Box::new(SplitMix64::new(seed)), None, players)
}

pub fn cards(codes: &str) -> Vec<Card> {
    codes
        .split_whitespace()
        .map(|c| c.parse().unwrap())
        .collect()
}

pub fn predict_all(bidding: &mut BiddingState, points: u16) {
    while bidding.completed_board().is_none() {
        bidding.predict(bidding.active_seat(), points).unwrap();
    }
}

/// Plays random legal cards to the end of the round.
fn play_out(board: &mut GameBoard, rng: &mut SplitMix64) {
    while board.round_result().is_none() {
        if board.reviewing_completed_trick() {
            board.continue_after_trick().unwrap();
            continue;
        }
        let seat = board.active_seat();
        assert!(seat < board.seats());
        let legal = board.legal_cards(seat);
        let card = legal[rng.next_int(legal.len() as i32) as usize];
        board.play(seat, card, true).unwrap();
    }
}

#[test]
fn it_is_a_jass_with_the_36_cards() {
    assert!(Variant::Differenzler.is_jass());
    assert!(!Variant::Differenzler.chooses_by_push());
    assert_eq!(Variant::Differenzler.deck_kind(), DeckKind::Jass36);
    assert_eq!(Variant::Differenzler.ranking(), Ranking::Jass);
    assert!(!Variant::Differenzler.has_hints());
    assert_eq!(
        serde_json::to_string(&Variant::Differenzler).unwrap(),
        "\"DIFFERENZLER\""
    );
}

#[test]
fn deals_nine_each_to_four_and_twelve_each_to_three() {
    for (players, each) in [(4, 9), (3, 12)] {
        let bidding = dealt(players, 0, 1);
        assert_eq!(bidding.seats(), players);
        for seat in 0..4 {
            let held = bidding.hand(seat).len();
            assert_eq!(held, if seat < players { each } else { 0 });
        }
        let packets = &bidding.deal_summary().packets;
        assert!(packets.iter().all(|p| p.cards == 3 && p.seat < players));
        assert_eq!(packets.len(), 12);
    }
}

#[test]
fn trump_is_the_dealers_last_card_and_shown_until_the_first_lead() {
    for players in [3, 4] {
        let mut bidding = dealt(players, 2, 5);
        assert_eq!(bidding.dealer(), 2);
        let shown = bidding.upturned_card().unwrap();
        assert_eq!(bidding.hand(2).last(), Some(&shown));
        predict_all(&mut bidding, 40);
        let mut board = bidding.into_board().unwrap();
        assert_eq!(board.trump(), Trump::from(shown.suit));
        assert_eq!(board.trump_card(), Some(shown));
        let leader = board.active_seat();
        assert_eq!(leader, (2 + 1) % players);
        let card = board.legal_cards(leader)[0];
        board.play(leader, card, false).unwrap();
        assert_eq!(board.trump_card(), None);
    }
}

#[test]
fn predictions_go_round_with_the_dealer_last() {
    let mut bidding = dealt(3, 1, 2);
    for (turn, seat) in [2, 0, 1].into_iter().enumerate() {
        assert_eq!(bidding.active_seat(), seat);
        assert!(bidding.completed_board().is_none());
        bidding.predict(seat, 10 * turn as u16).unwrap();
        assert_eq!(bidding.predictions()[seat], Some(10 * turn as u16));
    }
    let board = bidding.into_board().unwrap();
    // By seat: seat 2 spoke first, then 0, then the dealer.
    assert_eq!(board.predictions(), [10, 20, 0]);
}

#[test]
fn a_prediction_above_157_or_out_of_turn_is_refused() {
    let mut bidding = dealt(4, 3, 3);
    assert_eq!(bidding.predict(1, 10), Err(GameError::NotYourTurn));
    assert_eq!(bidding.predict(0, 158), Err(GameError::PredictionTooHigh));
    assert_eq!(bidding.predictions(), [None; 4]);
    bidding.predict(0, 157).unwrap();
    bidding
        .apply(1, AuctionDecision::Predict { points: 0 })
        .unwrap();
    let view = bidding.auction_view(2);
    assert_eq!(view.players, 4);
    assert_eq!(view.predictions, [Some(157), Some(0), None, None]);
}

#[test]
fn passing_and_bidding_are_refused_and_other_variants_take_no_prediction() {
    let mut bidding = dealt(4, 3, 3);
    assert!(bidding.pass(0).is_err());
    assert!(bidding.bid(0, 80, Trump::Hearts).is_err());
    assert!(bidding.choose(0, Trump::Hearts).is_err());
    assert!(!bidding.can_coinche(0));
    let mut classic = BiddingState::new(Variant::Classic, 0, Box::new(SplitMix64::new(1)));
    assert_eq!(
        classic.predict(1, 10),
        Err(GameError::PredictionOnlyInDifferenzler)
    );
}

#[test]
fn may_undertrump_only_without_the_suit_led() {
    let trick = cards("AH JS");
    let legal = |hand: &str, trumping| {
        rules::legal_cards_in(Ranking::Jass, &cards(hand), &trick, Trump::Spades, trumping)
    };
    // Void in hearts, with clubs: the low trump is allowed in Differenzler, not in Schieber.
    assert_eq!(legal("6S 7C", Trumping::Differenzler), cards("6S 7C"));
    assert_eq!(legal("6S 7C", Trumping::Jass), cards("7C"));
    // Holding hearts, the low trump is allowed in neither.
    assert_eq!(legal("6S 7H", Trumping::Differenzler), cards("7H"));
    assert_eq!(
        rules::illegal_reason_in(
            Ranking::Jass,
            &cards("6S 7H"),
            &trick,
            Trump::Spades,
            Trumping::Differenzler,
            "6S".parse().unwrap(),
        ),
        Some(rules::IllegalReason::MayNotUndertrump)
    );
}

#[test]
fn the_puur_need_not_follow_alone() {
    let legal = rules::legal_cards_in(
        Ranking::Jass,
        &cards("JS 7C"),
        &cards("AS"),
        Trump::Spades,
        Trumping::Differenzler,
    );
    assert_eq!(legal, cards("JS 7C"));
}

#[test]
fn whole_matches_of_random_legal_moves_run_to_twelve_deals() {
    for players in [3, 4] {
        for seed in 0..100_i64 {
            let mut rng = SplitMix64::new(seed);
            let mut score = MatchScore::differenzler(players);
            let mut dealer = seed as usize % players;
            let mut deck = None;
            for deal in 0..12 {
                let mut bidding = BiddingState::differenzler(
                    dealer,
                    Box::new(SplitMix64::new(seed * 100 + deal as i64)),
                    deck.take(),
                    players,
                );
                if deal > 0 {
                    assert_eq!(bidding.deal_summary().gathering, Gathering::Seats);
                }
                for seat in 0..players {
                    assert_eq!(bidding.hand(seat).len(), 36 / players);
                }
                while bidding.completed_board().is_none() {
                    let points = rng.next_int(158) as u16;
                    bidding.predict(bidding.active_seat(), points).unwrap();
                }
                let mut board = bidding.into_board().unwrap();
                assert!(board.belotes().is_empty());
                play_out(&mut board, &mut rng);
                assert_eq!(board.completed_tricks(), 36 / players);
                assert_eq!(board.scores(), (0, 0));
                let summary = board.round_summary().unwrap();
                let record = summary.differenzler.clone().unwrap();
                assert_eq!(record.dealer, dealer);
                assert_eq!(record.points.len(), players);
                assert_eq!(record.predictions.len(), players);
                assert_eq!(record.points.iter().sum::<u16>(), 157);
                assert_eq!(score.record_summary(summary), deal == 11);
                dealer = (dealer + 1) % players;
                deck = board.gathered_deck(dealer);
                assert_eq!(deck.as_ref().unwrap().cards().len(), 36);
            }
            assert_eq!(score.standings().unwrap().len(), players);
        }
    }
}

mod bots {
    use beelot_game::bidding::{AuctionDecision, BiddingState};
    use beelot_game::board::PlayView;
    use beelot_game::bot::BotStrategy;
    use beelot_game::bot::arena::arena_bot;
    use beelot_game::bot::rule_based::RuleBasedStrategy;
    use beelot_game::card::{Card, Trump, Variant};
    use beelot_game::{SplitMix64, bot::differenzler};

    use super::{cards, dealt};

    fn predicted(hand: &str) -> u16 {
        let mut view = dealt(4, 0, 1).auction_view(1);
        view.hand = cards(hand);
        view.upturned_card = Some("7S".parse().unwrap());
        differenzler::predict(&view)
    }

    #[test]
    fn a_hand_of_high_trumps_predicts_far_more_than_a_low_hand() {
        let strong = predicted("JS 9S AS KS AH AD AC KH 10H");
        let weak = predicted("6S 6H 7H 6D 7D 8D 6C 7C 8C");
        assert!(strong > 100, "{strong}");
        assert!(weak < 20, "{weak}");
        assert!(strong <= 157);
    }

    /// A view of the last seat to a trick of hearts, with the given hand and prediction, having taken nothing.
    fn last_to_play(prediction: u16) -> PlayView {
        let mut bidding = dealt(4, 0, 1);
        super::predict_all(&mut bidding, prediction);
        let mut view = bidding.into_board().unwrap().play_view(1);
        view.trump = Trump::Spades;
        view.seat = 0;
        view.hand = cards("AH 6H 7C");
        view.legal_cards = cards("AH 6H");
        view.current_trick = ["10H", "KH", "7H"]
            .iter()
            .zip(1..)
            .map(|(code, seat)| beelot_game::board::SeatCard {
                seat,
                card: code.parse().unwrap(),
            })
            .collect();
        view.tricks = Vec::new();
        view
    }

    #[test]
    fn short_of_its_prediction_it_takes_a_trick_and_past_it_ducks() {
        let take: Card = "AH".parse().unwrap();
        let duck: Card = "6H".parse().unwrap();
        assert_eq!(differenzler::choose_card(&last_to_play(60)), take);
        assert_eq!(differenzler::choose_card(&last_to_play(0)), duck);
    }

    /// The mean penalty per deal of `name` in one seat against the rule-based bot in the others, over seeded deals.
    fn mean_penalty(name: &str, players: usize, deals: i64) -> f64 {
        let bot = arena_bot(name).unwrap();
        let rules = RuleBasedStrategy::default();
        let mut rng = SplitMix64::new(99);
        let mut total = 0;
        for seed in 0..deals {
            let tried = seed as usize % players;
            let mut bidding = BiddingState::differenzler(
                (seed as usize / players) % players,
                Box::new(SplitMix64::new(seed)),
                None,
                players,
            );
            let baseline = name == "random";
            while bidding.completed_board().is_none() {
                let seat = bidding.active_seat();
                let view = bidding.auction_view(seat);
                let decision = if seat == tried && baseline {
                    AuctionDecision::Predict {
                        points: 157 / players as u16,
                    }
                } else if seat == tried {
                    bot.decide_auction(&view, &mut rng)
                } else {
                    rules.decide_auction(&view)
                };
                bidding.apply(seat, decision).unwrap();
            }
            let mut board = bidding.into_board().unwrap();
            while board.round_result().is_none() {
                if board.reviewing_completed_trick() {
                    board.continue_after_trick().unwrap();
                    continue;
                }
                let seat = board.active_seat();
                let view = board.play_view(seat);
                assert_eq!(view.variant, Variant::Differenzler);
                let card = if seat == tried {
                    bot.choose_card(&view, &mut rng)
                } else {
                    rules.choose_card(&view)
                };
                assert!(view.legal_cards.contains(&card));
                board.play(seat, card, true).unwrap();
            }
            let record = board.round_summary().unwrap().differenzler.unwrap();
            total += record.penalty(tried);
        }
        f64::from(total) / deals as f64
    }

    #[test]
    fn the_bot_pays_far_less_than_one_predicting_the_average_and_playing_at_random() {
        for players in [3, 4] {
            let bot = mean_penalty("current", players, 600);
            let baseline = mean_penalty("random", players, 600);
            println!("{players} players: bot {bot:.1}, baseline {baseline:.1}");
            assert!(bot < 0.6 * baseline, "{players}: {bot} against {baseline}");
        }
    }

    #[test]
    fn challenging_plays_the_same_cards_as_relaxed() {
        let challenging = arena_bot("challenging").unwrap();
        let rules = RuleBasedStrategy::default();
        let view = last_to_play(60);
        assert_eq!(
            challenging.choose_card(&view, &mut SplitMix64::new(1)),
            rules.choose_card(&view)
        );
    }
}

mod fixture {
    use std::fs;
    use std::path::Path;

    use beelot_game::SplitMix64;
    use beelot_game::bidding::BiddingState;
    use beelot_game::bot::BotStrategy;
    use beelot_game::bot::rule_based::RuleBasedStrategy;
    use beelot_game::card::Card;

    const FILE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/deals-differenzler.jsonl"
    );

    /// The recorded deals: a seed, a dealer and a table of three or four.
    const DEALS: [(i64, usize, usize); 4] = [(11, 3, 4), (23, 0, 4), (37, 2, 3), (41, 1, 3)];

    fn deal(seed: i64, dealer: usize, players: usize) -> BiddingState {
        BiddingState::differenzler(dealer, Box::new(SplitMix64::new(seed)), None, players)
    }

    /// Plays seeded deals with the rule-based bots and writes them in the fixtures' format.
    /// Run with `cargo test -p beelot-game --test differenzler -- --ignored record`.
    #[test]
    #[ignore = "records the fixture"]
    fn record() {
        let strategy = RuleBasedStrategy::default();
        let mut lines = Vec::new();
        for (seed, dealer, players) in DEALS {
            let mut state = deal(seed, dealer, players);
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
                    "seed": seed, "variant": "DIFFERENZLER", "players": players,
                    "announcements": false, "allTrumps": false, "dealer": dealer, "northSouth": "current",
                    "eastWest": "current", "steps": steps, "result": board.round_result(),
                    "summary": board.round_summary(),
                })
                .to_string(),
            );
        }
        fs::write(FILE, lines.join("\n") + "\n").unwrap();
    }

    /// Every recorded decision is what the bots decide now, and legal; the deal replays to the recorded summary.
    #[test]
    fn differenzler_fixtures_replay() {
        let text = fs::read_to_string(Path::new(FILE)).expect("fixtures/deals-differenzler.jsonl");
        let strategy = RuleBasedStrategy::default();
        let mut decisions = 0;
        for line in text.lines() {
            let recorded: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(recorded["variant"], "DIFFERENZLER");
            let number = |key: &str| recorded[key].as_u64().unwrap() as usize;
            let mut state = deal(
                recorded["seed"].as_i64().unwrap(),
                number("dealer"),
                number("players"),
            );
            let mut board = None;
            for step in recorded["steps"].as_array().unwrap() {
                if let Some(auction) = step.get("auction") {
                    let view = serde_json::from_value(auction["view"].clone()).unwrap();
                    let decision = serde_json::from_value(auction["decision"].clone()).unwrap();
                    assert_eq!(strategy.decide_auction(&view), decision);
                    state
                        .apply(auction["seat"].as_u64().unwrap() as usize, decision)
                        .unwrap();
                    decisions += 1;
                } else if let Some(play) = step.get("play") {
                    let board = board
                        .get_or_insert_with(|| state.completed_board().expect("predicted").clone());
                    let view: beelot_game::board::PlayView =
                        serde_json::from_value(play["view"].clone()).unwrap();
                    let card: Card = serde_json::from_value(play["card"].clone()).unwrap();
                    assert!(view.legal_cards.contains(&card));
                    assert_eq!(strategy.choose_card(&view), card);
                    board
                        .play(play["seat"].as_u64().unwrap() as usize, card, true)
                        .unwrap();
                    decisions += 1;
                } else if let Some(board) = board.as_mut() {
                    board.continue_after_trick().unwrap();
                }
            }
            let summary = serde_json::to_value(board.unwrap().round_summary().unwrap()).unwrap();
            assert_eq!(summary, recorded["summary"]);
        }
        // The last trick plays itself: eight tricks of four cards, eleven of three.
        assert_eq!(decisions, 2 * (4 + 32) + 2 * (3 + 33));
    }
}
