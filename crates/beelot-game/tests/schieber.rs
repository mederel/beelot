//! Schieber Jass (US-220): the 36-card pack, the schieben auction, the Jass trumping rule, the large Weis,
//! Stöck, the scoring with the contract's multiplier and the 5-point last trick, and the recorded deals.

mod common;

use std::fs;
use std::path::Path;

use beelot_game::announcements::{self, AnnouncementKind, Declared};
use beelot_game::bidding::BiddingState;
use beelot_game::board::{GameBoard, SchieberContract};
use beelot_game::bot::BotStrategy;
use beelot_game::bot::rule_based::RuleBasedStrategy;
use beelot_game::bot::turns::{play_turn, take_auction_turn};
use beelot_game::card::{Card, Rank, Seat, Suit, Trump};
use beelot_game::deck::{self, Deck};
use beelot_game::match_score::{MatchScore, default_target, targets};
use beelot_game::rules::{self, Trumping};
use beelot_game::scoring::RoundSummary;
use beelot_game::scoring::{Totals, score};
use beelot_game::{GameError, SplitMix64, Variant};

fn cards(codes: &str) -> Vec<Card> {
    codes.split(' ').map(|code| code.parse().unwrap()).collect()
}

fn card(code: &str) -> Card {
    code.parse().unwrap()
}

fn auction(seed: i64, dealer: Seat) -> BiddingState {
    BiddingState::new(Variant::Schieber, dealer, Box::new(SplitMix64::new(seed)))
}

/// A board from explicit hands, with the given contract.
fn board(hands: [&str; 4], trump: Trump, declarer: Seat, dealer: Seat) -> GameBoard {
    let hands: [Vec<Card>; 4] = hands.map(cards);
    GameBoard::from_schieber(hands, SchieberContract { trump, declarer }, dealer)
}

#[test]
fn nine_cards_each_are_dealt_in_three_packets_of_three() {
    let bidding = auction(7, 2);
    assert_eq!(Variant::Schieber.deck_size(), 36);
    for seat in 0..4 {
        assert_eq!(bidding.hand(seat).len(), 9, "seat {seat}");
    }
    let summary = bidding.deal_summary();
    let packets: Vec<usize> = summary
        .packets
        .iter()
        .filter(|packet| packet.seat == 0)
        .map(|packet| packet.cards)
        .collect();
    assert_eq!(packets, [3, 3, 3]);
    assert!(bidding.upturned_card().is_none(), "no card is turned up");
    assert_eq!(
        bidding.active_seat(),
        3,
        "the player after the dealer speaks first"
    );
    let mut all: Vec<Card> = (0..4)
        .flat_map(|seat| bidding.hand(seat).to_vec())
        .collect();
    all.sort_by_key(|card| (card.suit.ordinal(), card.rank as usize));
    all.dedup();
    assert_eq!(all.len(), 36);
    assert!(all.iter().any(|card| card.rank == Rank::Six));
}

#[test]
fn a_contract_ends_the_auction_and_the_forehand_leads() {
    let mut bidding = auction(7, 0);
    assert_eq!(bidding.active_seat(), 1);
    bidding.name_contract(1, Trump::Hearts).unwrap();
    let board = bidding
        .completed_board()
        .expect("the auction is over")
        .clone();
    assert_eq!(board.variant(), Variant::Schieber);
    assert_eq!(board.trump(), Trump::Hearts);
    assert_eq!(board.declarer(), 1);
    assert_eq!(board.contract_value(), 2, "hearts score double");
    assert_eq!(
        board.active_seat(),
        1,
        "the forehand leads even when it did not declare"
    );
    assert_eq!(board.tricks_per_round(), 9);
    assert!(board.announcements(), "Schieber always plays with Weis");
}

#[test]
fn schieben_obliges_the_partner_who_may_not_schieben_back() {
    let mut bidding = auction(7, 0);
    bidding.schieben(1).unwrap();
    assert_eq!(bidding.active_seat(), 3, "the partner is to speak");
    assert!(bidding.auction_view(3).schoben);
    assert_eq!(
        bidding.schieben(3),
        Err(GameError::MustNameAContract),
        "the schoben-to partner must name a contract"
    );
    bidding.name_contract(3, Trump::Obenabe).unwrap();
    let board = bidding.completed_board().expect("over").clone();
    assert_eq!(board.declarer(), 3);
    assert_eq!(board.trump(), Trump::Obenabe);
    assert_eq!(board.contract_value(), 3, "Obenabe scores treble");
    assert_eq!(board.active_seat(), 1, "the forehand still leads");
    assert_eq!(bidding.auction().len(), 2);
    assert!(matches!(
        bidding.auction()[0].r#type,
        beelot_game::bidding::CallType::Schieben
    ));
}

#[test]
fn there_is_no_pass_and_obenabe_undenufe_can_be_switched_off() {
    let mut bidding = auction(7, 0).with_obenabe_undenufe(false);
    assert!(!bidding.auction_view(1).obenabe_undenufe);
    assert_eq!(bidding.pass(1), Err(GameError::NoPassInSchieber));
    assert_eq!(
        bidding.name_contract(1, Trump::Obenabe),
        Err(GameError::ObenabeUndenufeNotPlayed)
    );
    assert_eq!(
        bidding.name_contract(1, Trump::Undenufe),
        Err(GameError::ObenabeUndenufeNotPlayed)
    );
    assert_eq!(
        bidding.name_contract(1, Trump::AllTrumps),
        Err(GameError::InvalidBid),
        "all trumps is no Schieber contract"
    );
    bidding
        .name_contract(1, Trump::Undenufe.suit().map_or(Trump::Clubs, Trump::from))
        .unwrap();
    assert!(bidding.completed_board().is_some());
}

#[test]
fn out_of_turn_calls_are_refused() {
    let mut bidding = auction(7, 0);
    assert_eq!(
        bidding.name_contract(0, Trump::Clubs),
        Err(GameError::NotYourTurn)
    );
    assert_eq!(bidding.schieben(0), Err(GameError::NotYourTurn));
    bidding.name_contract(1, Trump::Clubs).unwrap();
    assert_eq!(bidding.schieben(2), Err(GameError::AuctionEnded));
}

#[test]
fn jass_play_follows_suit_and_trumps_optionally_but_never_undertrumps() {
    let trump = Trump::Hearts;
    // Non-trump led, no trump played yet: follow suit or play any trump.
    let legal = rules::legal_cards_with(&cards("AS KS 7H 8C"), &cards("QS"), trump, Trumping::Jass);
    assert!(legal.contains(&card("AS")) && legal.contains(&card("KS")));
    assert!(
        legal.contains(&card("7H")),
        "a trump may be played when following"
    );
    assert!(!legal.contains(&card("8C")));
    // A trump is winning: a player holding a non-trump may not undertrump.
    let legal = rules::legal_cards_with(
        &cards("AS 7H 9H 8C"),
        &cards("QS KH"),
        trump,
        Trumping::Jass,
    );
    assert!(legal.contains(&card("AS")));
    assert!(legal.contains(&card("9H")), "the nine overtrumps the king");
    assert!(
        !legal.contains(&card("7H")),
        "no undertrumping while a non-trump is held"
    );
    assert!(!legal.contains(&card("8C")));
    // A player holding nothing but trumps may undertrump.
    let legal = rules::legal_cards_with(&cards("7H 8H"), &cards("QS 9H"), trump, Trumping::Jass);
    assert_eq!(legal, cards("7H 8H"));
    // Cannot follow, no trump played: any card.
    let legal = rules::legal_cards_with(&cards("7H 8C 8D"), &cards("AS"), trump, Trumping::Jass);
    assert_eq!(legal, cards("7H 8C 8D"));
    // Trumps led: follow with a trump, any one.
    let legal = rules::legal_cards_with(&cards("7H JH 8C"), &cards("KH"), trump, Trumping::Jass);
    assert_eq!(legal, cards("7H JH"));
    // The Puur exception: a player whose only trump is the jack may play anything on a trump lead.
    let legal = rules::legal_cards_with(&cards("JH 8C"), &cards("KH"), trump, Trumping::Jass);
    assert_eq!(legal, cards("JH 8C"));
    // Under Obenabe and Undenufe: follow suit, otherwise any card.
    for no_trump in [Trump::Obenabe, Trump::Undenufe] {
        let legal =
            rules::legal_cards_with(&cards("AS 7H 8C"), &cards("KS"), no_trump, Trumping::Jass);
        assert_eq!(legal, cards("AS"));
        let legal =
            rules::legal_cards_with(&cards("AS 7H 8C"), &cards("QS"), no_trump, Trumping::Jass);
        assert_eq!(legal, cards("AS"));
        let legal =
            rules::legal_cards_with(&cards("7H 8C"), &cards("AS"), no_trump, Trumping::Jass);
        assert_eq!(legal, cards("7H 8C"));
    }
}

#[test]
fn card_ranks_and_points_are_the_jass_ones() {
    // Trump suit: J 20, 9 14, A 11, 10 10, K 4, Q 3; side suits A 11, 10 10, K 4, Q 3, J 2.
    assert_eq!(rules::points(card("JH"), Trump::Hearts), 20);
    assert_eq!(rules::points(card("9H"), Trump::Hearts), 14);
    assert_eq!(rules::points(card("6H"), Trump::Hearts), 0);
    assert_eq!(rules::points(card("AS"), Trump::Hearts), 11);
    assert_eq!(rules::points(card("JC"), Trump::Hearts), 2);
    assert_eq!(rules::points(card("6C"), Trump::Hearts), 0);
    // Under Obenabe and Undenufe the eights count 8: 152 card points, 157 with the last trick.
    for no_trump in [Trump::Obenabe, Trump::Undenufe] {
        let total: i32 = beelot_game::card::Suit::ALL
            .into_iter()
            .flat_map(|suit| {
                Rank::ALL_NINE
                    .into_iter()
                    .map(move |rank| Card::new(rank, suit))
            })
            .map(|card| rules::points(card, no_trump))
            .sum();
        assert_eq!(total, 152, "{no_trump:?}");
        assert_eq!(rules::points(card("8C"), no_trump), 8);
        assert_eq!(rules::points(card("AC"), no_trump), 11);
    }
    // Undenufe inverts the suits: the six beats the ace.
    assert!(
        rules::strength(card("6C"), Trump::Undenufe) > rules::strength(card("AC"), Trump::Undenufe)
    );
    assert!(
        rules::strength(card("AC"), Trump::Obenabe) > rules::strength(card("6C"), Trump::Obenabe)
    );
    assert!(
        rules::strength(card("JH"), Trump::Hearts) > rules::strength(card("9H"), Trump::Hearts)
    );
    // A suit contract's pack also holds 152 card points.
    let total: i32 = beelot_game::card::Suit::ALL
        .into_iter()
        .flat_map(|suit| {
            Rank::ALL_NINE
                .into_iter()
                .map(move |rank| Card::new(rank, suit))
        })
        .map(|card| rules::points(card, Trump::Hearts))
        .sum();
    assert_eq!(total, 152);
}

#[test]
fn the_last_trick_scores_five_and_the_deck_is_gathered_for_the_next_deal() {
    let strategy = RuleBasedStrategy::default();
    for seed in 0..20 {
        let mut bidding = auction(seed, (seed % 4) as usize);
        while bidding.completed_board().is_none() {
            take_auction_turn(&mut bidding, &strategy).unwrap();
        }
        let mut board = bidding.into_board().unwrap();
        while board.round_result().is_none() {
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
                continue;
            }
            play_turn(&mut board, &strategy).unwrap();
        }
        let result = board.round_result().unwrap();
        assert_eq!(
            result.north_south_dix_de_der + result.east_west_dix_de_der,
            5,
            "the last trick is worth 5 in Schieber Jass"
        );
        assert_eq!(
            result.north_south_card_points + result.east_west_card_points,
            152
        );
        let next_dealer = (seed as usize + 1) % 4;
        let deck = board
            .gathered_deck(next_dealer)
            .expect("the piles are the whole pack");
        assert_eq!(deck.cards().len(), 36);
    }
}

#[test]
fn the_stock_is_the_king_and_queen_of_trumps() {
    let mut b = board(
        [
            "KH QH 6C 7C 8C 9C 10C JC AC",
            "6D 7D 8D 9D 10D JD QD KD AD",
            "6H 7H 8H 9H 10H JH AH 6S 7S",
            "8S 9S 10S JS QS KS AS QC KC",
        ],
        Trump::Hearts,
        0,
        3,
    );
    assert_eq!(
        b.belotes().len(),
        1,
        "seat 0 holds the king and queen of trumps"
    );
    assert_eq!(b.belotes()[0].seat, 0);
    // The dealer is 3, so seat 0 leads: it leads the king of trumps and declares the Stöck.
    assert_eq!(b.active_seat(), 0);
    b.play(0, card("KH"), true).unwrap();
    assert!(b.last_belote().is_some_and(|d| !d.rebelote));
    // Finish the first trick, then play the rest of the round, the queen among it.
    let mut played_q = false;
    while b.round_result().is_none() {
        if b.reviewing_completed_trick() {
            b.continue_after_trick().unwrap();
            continue;
        }
        let seat = b.active_seat();
        let legal = b.legal_cards(seat);
        let pick = if seat == 0 && legal.contains(&card("QH")) {
            played_q = true;
            card("QH")
        } else {
            legal[0]
        };
        b.play(seat, pick, false).unwrap();
    }
    assert!(played_q, "the queen was played");
    assert!(
        b.last_belote().is_some_and(|d| d.rebelote),
        "the second card confirms the Stöck"
    );
    let result = b.round_result().unwrap();
    assert_eq!(result.north_south_belote_bonus, 20, "the Stöck scores 20");
}

fn totals(
    ns_cards: i32,
    ew_cards: i32,
    ns_dix: i32,
    ns_tricks: i32,
    factor: i32,
    ns_belote: i32,
    ns_ann: i32,
) -> Totals {
    Totals {
        variant: Variant::Schieber,
        north_south_declares: true,
        contract_value: factor,
        coinched: false,
        recontra: false,
        no_trumps: false,
        doublings: 0,
        north_south_jack_of_trumps: false,
        north_south_card_points: ns_cards,
        east_west_card_points: ew_cards,
        north_south_dix_de_der: ns_dix,
        east_west_dix_de_der: 5 - ns_dix,
        north_south_belote: ns_belote,
        east_west_belote: 0,
        north_south_tricks: ns_tricks,
        north_south_announcements: ns_ann,
        east_west_announcements: 0,
    }
}

#[test]
fn schieber_scores_each_team_its_points_times_the_contract_factor() {
    // Hearts (×2): North–South took 100 of the 157, no Stöck, no Weis.
    let result = score(&totals(95, 57, 5, 5, 2, 0, 0), &[]);
    assert_eq!(result.north_south_awarded, 200);
    assert_eq!(result.east_west_awarded, 114);
    assert!(result.contract_made, "the taker took more than the defence");
    // Clubs (×1) with a Stöck and Weis for the declaring team.
    let result = score(&totals(80, 72, 5, 6, 1, 20, 100), &[]);
    assert_eq!(result.north_south_awarded, 205);
    assert_eq!(result.east_west_awarded, 72);
    // Obenabe (×3).
    let result = score(&totals(70, 82, 5, 4, 3, 0, 0), &[]);
    assert_eq!(result.north_south_awarded, 225);
    assert_eq!(result.east_west_awarded, 246);
    assert!(!result.contract_made);
    // Undenufe (×4), and a capot: 152 + 5 + 100 match bonus, times 4.
    let mut t = totals(152, 0, 5, 9, 4, 0, 0);
    let result = score(&t, &[]);
    assert_eq!(result.north_south_awarded, 1028);
    assert_eq!(result.east_west_awarded, 0);
    assert_eq!(result.capot_team, Some(beelot_game::Team::NorthSouth));
    t.east_west_card_points = 152;
    t.north_south_card_points = 0;
    t.north_south_tricks = 0;
    t.north_south_dix_de_der = 0;
    t.east_west_dix_de_der = 5;
    let result = score(&t, &[]);
    assert_eq!(result.east_west_awarded, 1028);
    assert_eq!(result.capot_team, Some(beelot_game::Team::EastWest));
}

#[test]
fn the_large_weis_are_found_and_the_best_team_scores_them_all() {
    // A sequence of five (100) and four kings (100) sharing cards, plus a trump tierce.
    let hand = cards("KH QH JH 10H 9H KC KD KS AC");
    let found = announcements::find_for(Variant::Schieber, &hand, Trump::Hearts);
    let kinds: Vec<(AnnouncementKind, i32)> = found.iter().map(|a| (a.kind, a.value)).collect();
    assert!(
        kinds.contains(&(AnnouncementKind::Cent, 100)),
        "five in a row: {found:?}"
    );
    assert!(
        kinds.contains(&(AnnouncementKind::Carre, 100)),
        "four kings: {found:?}"
    );
    // The five of hearts is in trumps, so it beats the four kings at equal value... the sequence wins the tie.
    let declared = vec![Declared {
        seat: 0,
        announcements: found.clone(),
    }];
    let best = announcements::best_seat_for(Variant::Schieber, &declared, Trump::Hearts);
    assert_eq!(best, Some(0));
    // A nine in a row is worth 300.
    let all_hearts: Vec<Card> = Rank::ALL_NINE
        .iter()
        .map(|&rank| Card::new(rank, Suit::Hearts))
        .collect();
    let found = announcements::find_for(Variant::Schieber, &all_hearts, Trump::Spades);
    assert!(
        found
            .iter()
            .any(|a| a.kind == AnnouncementKind::Neun && a.value == 300),
        "{found:?}"
    );
    // Sequences of six, seven and eight.
    let six: Vec<Card> = [
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
    ]
    .iter()
    .map(|&rank| Card::new(rank, Suit::Clubs))
    .collect();
    let found = announcements::find_for(Variant::Schieber, &six, Trump::Spades);
    assert!(
        found
            .iter()
            .any(|a| a.kind == AnnouncementKind::Sechs && a.value == 150),
        "{found:?}"
    );
    // Four jacks are worth 200, four nines 150.
    let jacks = cards("JC JD JH JS");
    let found = announcements::find_for(Variant::Schieber, &jacks, Trump::Spades);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].value, 200);
    // Under Undenufe the comparison is reversed: 6-7-8 is the highest tierce.
    let low = announcements::find_for(Variant::Schieber, &cards("6C 7C 8C"), Trump::Undenufe);
    let high = announcements::find_for(Variant::Schieber, &cards("QC KC AC"), Trump::Undenufe);
    assert_eq!(
        announcements::compare_schieber_strength(&low[0], &high[0], Trump::Undenufe),
        std::cmp::Ordering::Greater
    );
}

#[test]
fn bots_play_whole_legal_rounds_and_matches_to_the_target() {
    let strategy = RuleBasedStrategy::default();
    assert_eq!(default_target(Variant::Schieber), 1_000);
    assert_eq!(targets(Variant::Schieber), &[1_000, 1_500, 3_000]);
    let mut score = MatchScore::for_variant(Variant::Schieber);
    let mut rounds = 0;
    while !score.complete() && rounds < 200 {
        let dealer = rounds % 4;
        let mut bidding = auction(1_000 + rounds as i64, dealer);
        while bidding.completed_board().is_none() {
            take_auction_turn(&mut bidding, &strategy).unwrap();
        }
        let mut board = bidding.into_board().unwrap();
        while board.round_result().is_none() {
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
                continue;
            }
            let seat = board.active_seat();
            let view = board.play_view(seat);
            let chosen = strategy.choose_card(&view);
            assert!(
                view.legal_cards.contains(&chosen),
                "{chosen:?} legal in {view:?}"
            );
            play_turn(&mut board, &strategy).unwrap();
        }
        let summary: RoundSummary = board.round_summary().unwrap();
        assert_eq!(summary.contract_value, Some(board.contract_value()));
        score.record_summary(summary);
        rounds += 1;
    }
    assert!(score.complete(), "the match ended in {rounds} rounds");
    assert!(score.winner().is_some());
}

const FILE: &str = "../../fixtures/deals-schieber.jsonl";

/// Run with `cargo test -p beelot-game --test schieber -- --ignored record`.
#[test]
#[ignore = "records the fixture"]
fn record() {
    let strategy = RuleBasedStrategy::default();
    let mut lines = Vec::new();
    for seed in [11_i64, 23, 37] {
        let mut state = auction(seed, 3).with_obenabe_undenufe(true);
        let mut steps = Vec::new();
        while state.completed_board().is_none() {
            let seat = state.active_seat();
            let view = state.auction_view(seat);
            let decision = strategy.decide_auction(&view);
            steps.push(
                serde_json::json!({"auction": {"seat": seat, "view": view, "decision": decision}}),
            );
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
                "seed": seed, "variant": "SCHIEBER", "obenabeUndenufe": true, "announcements": true,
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
    let text = fs::read_to_string(Path::new(FILE)).expect("fixtures/deals-schieber.jsonl");
    let strategy = RuleBasedStrategy::default();
    let mut decisions = 0;
    for line in text.lines() {
        let recorded: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(recorded["variant"], "SCHIEBER");
        let mut state = auction(
            recorded["seed"].as_i64().unwrap(),
            recorded["dealer"].as_u64().unwrap() as usize,
        )
        .with_obenabe_undenufe(recorded["obenabeUndenufe"].as_bool().unwrap());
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
    assert!(decisions > 100);
}

#[test]
fn a_36_card_deck_is_a_whole_pack_once_each() {
    let mut rng = SplitMix64::new(3);
    let deck = Deck::shuffled(&mut rng, deck::SIZE36);
    assert_eq!(deck.cards().len(), 36);
    let mut sorted = deck.cards().to_vec();
    sorted.sort_by_key(|card| (card.suit.ordinal(), card.rank as usize));
    sorted.dedup();
    assert_eq!(sorted.len(), 36);
    // The 32-card pack is unchanged.
    let deck = Deck::shuffled(&mut rng, deck::SIZE);
    assert_eq!(deck.cards().len(), 32);
    assert!(deck.cards().iter().all(|card| card.rank != Rank::Six));
}
