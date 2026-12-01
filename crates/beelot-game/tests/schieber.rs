//! Schieber Jass (US-220): the Jass ranking and points, the play rules, the choosing of the trump, Weis and Stöck, the
//! scoring with its multipliers and the end of a match. Sources: Pagat's Schieber and Swiss Jass pages, see
//! `docs/superpowers/specs/2026-11-29-schieber-design.md`.

use beelot_game::rules::{self, Ranking, Trumping};
use beelot_game::{Card, DeckKind, SchieberRules, Suit, Trump, Variant};

fn cards(text: &str) -> Vec<Card> {
    text.split_whitespace()
        .map(|card| card.parse().unwrap())
        .collect()
}

fn card(text: &str) -> Card {
    text.parse().unwrap()
}

fn legal(hand: &str, trick: &str, trump: Trump) -> Vec<Card> {
    rules::legal_cards_in(
        Ranking::Jass,
        &cards(hand),
        &cards(trick),
        trump,
        Trumping::Jass,
    )
}

#[test]
fn schieber_is_a_36_card_game_of_nine_tricks() {
    assert_eq!(Variant::Schieber.seat_count(), 4);
    assert_eq!(Variant::Schieber.deck_kind(), DeckKind::Jass36);
    assert_eq!(Variant::Schieber.tricks_per_round(), 9);
    assert!(!Variant::Schieber.has_hints());
    assert_eq!(Variant::Schieber.ranking(), Ranking::Jass);
    assert_eq!(Variant::Classic.ranking(), Ranking::Belote);
    assert_eq!(
        serde_json::to_string(&Variant::Schieber).unwrap(),
        "\"SCHIEBER\""
    );
    assert_eq!(
        serde_json::to_string(&Trump::BottomUp).unwrap(),
        "\"BOTTOM_UP\""
    );
    assert!(SchieberRules::default().multipliers);
}

#[test]
fn jass_points_make_152_in_the_cards_in_every_mode() {
    let modes = [
        Trump::Clubs,
        Trump::Diamonds,
        Trump::Hearts,
        Trump::Spades,
        Trump::NoTrumps,
        Trump::BottomUp,
    ];
    for trump in modes {
        let total: i32 = Card::jass_deck()
            .into_iter()
            .map(|card| rules::points_in(Ranking::Jass, card, trump))
            .sum();
        assert_eq!(total, 152, "{trump:?}");
    }
    assert_eq!(
        rules::points_in(Ranking::Jass, card("JH"), Trump::Hearts),
        20
    );
    assert_eq!(
        rules::points_in(Ranking::Jass, card("9H"), Trump::Hearts),
        14
    );
    assert_eq!(
        rules::points_in(Ranking::Jass, card("8H"), Trump::NoTrumps),
        8
    );
    assert_eq!(
        rules::points_in(Ranking::Jass, card("8H"), Trump::Hearts),
        0
    );
    assert_eq!(
        rules::points_in(Ranking::Jass, card("AS"), Trump::BottomUp),
        11
    );
    assert_eq!(
        rules::points_in(Ranking::Jass, card("6S"), Trump::BottomUp),
        0
    );
}

#[test]
fn the_ten_ranks_below_the_queen() {
    for trump in [Trump::Hearts, Trump::Spades, Trump::NoTrumps] {
        assert!(
            rules::strength_in(Ranking::Jass, card("10S"), trump)
                < rules::strength_in(Ranking::Jass, card("QS"), trump),
            "{trump:?}"
        );
    }
    assert!(
        rules::strength_in(Ranking::Jass, card("9S"), Trump::Spades)
            > rules::strength_in(Ranking::Jass, card("AS"), Trump::Spades)
    );
    // The Belote order is unchanged: the 10 beats the King.
    assert!(
        rules::strength_in(Ranking::Belote, card("10S"), Trump::Hearts)
            > rules::strength_in(Ranking::Belote, card("KS"), Trump::Hearts)
    );
}

#[test]
fn undenufe_six_beats_ace() {
    let trick = cards("AS 6S 7H");
    assert_eq!(
        rules::winning_index_in(Ranking::Jass, &trick, Trump::BottomUp),
        1
    );
    assert_eq!(
        rules::winning_index_in(Ranking::Jass, &trick, Trump::NoTrumps),
        0
    );
    assert_eq!(
        rules::winning_index_in(Ranking::Jass, &cards("10S 6H"), Trump::Hearts),
        1
    );
}

#[test]
fn may_trump_when_able_to_follow() {
    assert_eq!(legal("7S 6H", "AS", Trump::Hearts), cards("7S 6H"));
}

#[test]
fn no_undertrumping_while_holding_a_plain_card() {
    assert_eq!(legal("6H 7C", "AS 10H", Trump::Hearts), cards("7C"));
    // Able to follow: the spade, or a trump higher than the 10.
    assert_eq!(legal("6H QH 7S", "AS 10H", Trump::Hearts), cards("QH 7S"));
}

#[test]
fn undertrumping_allowed_with_only_trumps() {
    assert_eq!(legal("6H 7H", "AS 10H", Trump::Hearts), cards("6H 7H"));
}

#[test]
fn trumps_led_must_be_followed() {
    assert_eq!(legal("6H 7C", "QH", Trump::Hearts), cards("6H"));
}

#[test]
fn the_lone_puur_need_not_follow_trumps() {
    assert_eq!(legal("JH 7C", "6H", Trump::Hearts), cards("JH 7C"));
}

#[test]
fn the_puur_exemption_needs_trumps_led() {
    // A spade led: follow, or trump with the Puur.
    assert_eq!(legal("JH 7S", "AS", Trump::Hearts), cards("JH 7S"));
    // No spade: any card, and the Puur is no undertrump while no trump is in the trick.
    assert_eq!(legal("JH 7C", "AS", Trump::Hearts), cards("JH 7C"));
}

#[test]
fn no_duty_to_overtrump_trumps_led() {
    assert_eq!(legal("6H AH", "QH", Trump::Hearts), cards("6H AH"));
}

#[test]
fn no_trump_modes_follow_suit_or_play_anything() {
    assert_eq!(legal("7S 6H", "AS", Trump::NoTrumps), cards("7S"));
    assert_eq!(legal("7C 6H", "AS", Trump::BottomUp), cards("7C 6H"));
}

#[test]
fn an_illegal_jass_card_has_a_reason() {
    use beelot_game::IllegalReason;
    let reason = rules::illegal_reason_in(
        Ranking::Jass,
        &cards("6H 7C"),
        &cards("AS 10H"),
        Trump::Hearts,
        Trumping::Jass,
        card("6H"),
    );
    assert_eq!(reason, Some(IllegalReason::MayNotUndertrump));
    let reason = rules::illegal_reason_in(
        Ranking::Jass,
        &cards("6H 7C"),
        &cards("QH"),
        Trump::Hearts,
        Trumping::Jass,
        card("7C"),
    );
    assert_eq!(reason, Some(IllegalReason::MustFollow(Suit::Hearts)));
}

mod choosing {
    use beelot_game::bidding::{AuctionDecision, BiddingState, CallType};
    use beelot_game::deck::Deck;
    use beelot_game::{Card, DeckKind, GameError, SplitMix64, Trump, Variant};

    fn first_deal(dealer: usize, seed: i64) -> BiddingState {
        BiddingState::new(Variant::Schieber, dealer, Box::new(SplitMix64::new(seed)))
    }

    fn seven_of_clubs() -> Card {
        "7C".parse().unwrap()
    }

    #[test]
    fn schieber_deals_nine_in_threes() {
        let state = first_deal(0, 1);
        let summary = state.deal_summary();
        assert_eq!(summary.packets.len(), 12);
        assert!(summary.packets.iter().all(|packet| packet.cards == 3));
        for seat in 0..4 {
            assert_eq!(state.hand(seat).len(), 9);
        }
    }

    #[test]
    fn the_holder_of_the_seven_of_clubs_chooses_first() {
        for seed in 1..=20 {
            let drawn = (seed % 4) as usize;
            let state = first_deal(drawn, seed);
            let forehand = state.forehand();
            assert_eq!(state.active_seat(), forehand);
            assert!(
                state.hand(forehand).contains(&seven_of_clubs()),
                "seed {seed}"
            );
            assert_eq!(state.deal_summary().dealer_seat, drawn, "seed {seed}");
            assert_eq!(state.dealer(), (forehand + 3) % 4, "seed {seed}");
        }
    }

    #[test]
    fn a_gathered_deal_keeps_forehand_after_the_dealer() {
        let shuffled = Deck::shuffled_kind(DeckKind::Jass36, &mut SplitMix64::new(5));
        let (north_south, east_west) = shuffled.cards().split_at(18);
        let deck = Deck::gathered_piles(north_south, east_west, true);
        let state = BiddingState::dealt_from(
            Variant::Schieber,
            2,
            Box::new(SplitMix64::new(6)),
            Some(deck),
        );
        assert_eq!(state.dealer(), 2);
        assert_eq!(state.forehand(), 3);
        assert_eq!(state.active_seat(), 3);
    }

    #[test]
    fn schieben_passes_the_choice_to_the_partner() {
        let mut state = first_deal(0, 3);
        let forehand = state.forehand();
        assert!(!state.pushed());
        state.apply(forehand, AuctionDecision::Pass).unwrap();
        assert!(state.pushed());
        assert_eq!(state.active_seat(), (forehand + 2) % 4);
        assert_eq!(state.auction()[0].r#type, CallType::Pass);
        assert!(state.auction_view(state.active_seat()).pushed);
        assert!(state.completed_board().is_none());
    }

    #[test]
    fn the_partner_cannot_push_back() {
        let mut state = first_deal(0, 3);
        let forehand = state.forehand();
        state.apply(forehand, AuctionDecision::Pass).unwrap();
        let partner = (forehand + 2) % 4;
        assert_eq!(
            state.apply(partner, AuctionDecision::Pass),
            Err(GameError::MustChoose)
        );
    }

    #[test]
    fn every_mode_can_be_chosen() {
        let modes = [
            Trump::Clubs,
            Trump::Diamonds,
            Trump::Hearts,
            Trump::Spades,
            Trump::NoTrumps,
            Trump::BottomUp,
        ];
        for trump in modes {
            let mut state = first_deal(1, 4);
            let forehand = state.forehand();
            state
                .apply(forehand, AuctionDecision::Choose { trump })
                .unwrap();
            let board = state.completed_board().expect("the trump is chosen");
            assert_eq!(board.trump(), trump);
            assert_eq!(board.declarer(), forehand);
            assert_eq!(board.active_seat(), forehand, "forehand leads");
            assert_eq!(state.auction()[0].r#type, CallType::Trump);
        }
    }

    #[test]
    fn the_partner_chooses_after_a_push_and_forehand_still_leads() {
        let mut state = first_deal(1, 4);
        let forehand = state.forehand();
        state.apply(forehand, AuctionDecision::Pass).unwrap();
        let partner = (forehand + 2) % 4;
        state
            .apply(
                partner,
                AuctionDecision::Choose {
                    trump: Trump::BottomUp,
                },
            )
            .unwrap();
        let board = state.completed_board().unwrap();
        assert_eq!(board.declarer(), partner);
        assert_eq!(board.active_seat(), forehand);
    }

    #[test]
    fn only_forehand_and_their_partner_choose() {
        let mut state = first_deal(1, 4);
        let opponent = (state.forehand() + 1) % 4;
        assert_eq!(
            state.apply(
                opponent,
                AuctionDecision::Choose {
                    trump: Trump::Hearts
                }
            ),
            Err(GameError::NotYourTurn)
        );
    }

    #[test]
    fn bottom_up_is_refused_outside_jass() {
        let mut state = BiddingState::new(Variant::Contree, 0, Box::new(SplitMix64::new(1)));
        let active = state.active_seat();
        assert_eq!(
            state.apply(
                active,
                AuctionDecision::Choose {
                    trump: Trump::BottomUp
                }
            ),
            Err(GameError::TrumpChoiceOnlyInClassic)
        );
    }

    #[test]
    fn the_last_trick_scores_five_and_the_cards_152() {
        let mut state = first_deal(0, 8);
        let forehand = state.forehand();
        state
            .apply(
                forehand,
                AuctionDecision::Choose {
                    trump: Trump::NoTrumps,
                },
            )
            .unwrap();
        let mut board = state.into_board().unwrap();
        while board.round_result().is_none() {
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
                continue;
            }
            let seat = board.active_seat();
            let card = board.legal_cards(seat)[0];
            board.play(seat, card, false).unwrap();
        }
        let result = board.round_result().unwrap();
        assert_eq!(
            result.north_south_card_points + result.east_west_card_points,
            152
        );
        assert_eq!(
            result.north_south_dix_de_der + result.east_west_dix_de_der,
            5
        );
    }
}

mod weis {
    use std::cmp::Ordering;

    use beelot_game::announcements::{self, Announcement, AnnouncementKind};
    use beelot_game::bidding::{AuctionDecision, BiddingState};
    use beelot_game::board::{GameBoard, SchieberContract};
    use beelot_game::{Card, SchieberRules, SplitMix64, Trump, Variant};

    use super::cards;

    fn weis(hand: &str, trump: Trump) -> Vec<Announcement> {
        announcements::find_for(Variant::Schieber, &cards(hand), trump)
    }

    fn single(hand: &str, trump: Trump) -> Announcement {
        let found = weis(hand, trump);
        assert_eq!(found.len(), 1, "{found:?}");
        found.into_iter().next().unwrap()
    }

    fn compare(a: &str, b: &str, trump: Trump) -> Ordering {
        announcements::compare_jass_strength(&single(a, trump), &single(b, trump), trump)
    }

    #[test]
    fn jass_weis_values() {
        assert!(
            weis("9S 9H 9D 9C", Trump::Hearts).is_empty(),
            "four 9s are no Weis"
        );
        assert_eq!(single("JS JH JD JC", Trump::Hearts).value, 200);
        assert_eq!(single("AS AH AD AC", Trump::Hearts).value, 100);
        assert_eq!(single("10S 10H 10D 10C", Trump::Hearts).value, 100);
        let low = single("6S 7S 8S", Trump::Hearts);
        assert_eq!((low.kind, low.value), (AnnouncementKind::Tierce, 20));
        assert_eq!(single("6S 7S 8S 9S", Trump::Hearts).value, 50);
        assert_eq!(single("6S 7S 8S 9S 10S JS QS", Trump::Hearts).value, 100);
    }

    #[test]
    fn a_sequence_of_five_beats_four_aces() {
        assert_eq!(
            compare("6S 7S 8S 9S 10S", "AS AH AD AC", Trump::Hearts),
            Ordering::Greater
        );
    }

    #[test]
    fn four_aces_beat_a_sequence_of_four_and_four_kings() {
        assert_eq!(
            compare("AS AH AD AC", "JS QS KS AS", Trump::Hearts),
            Ordering::Greater
        );
        assert_eq!(
            compare("AS AH AD AC", "KS KH KD KC", Trump::Hearts),
            Ordering::Greater
        );
        assert_eq!(
            compare("QS QH QD QC", "10S 10H 10D 10C", Trump::Hearts),
            Ordering::Greater
        );
        assert_eq!(
            compare("JS JH JD JC", "6S 7S 8S 9S 10S JS QS", Trump::Hearts),
            Ordering::Greater
        );
    }

    #[test]
    fn a_longer_then_higher_sequence_wins() {
        assert_eq!(
            compare("6S 7S 8S 9S 10S 6H", "10H JH QH KH AH", Trump::Clubs),
            Ordering::Less,
            "equal length: the higher top card"
        );
        assert_eq!(
            compare("6S 7S 8S 9S 10S JS", "10H JH QH KH AH", Trump::Clubs),
            Ordering::Greater,
            "six in a row beat five"
        );
    }

    #[test]
    fn a_trump_sequence_breaks_a_tie() {
        assert_eq!(
            compare("6H 7H 8H", "6S 7S 8S", Trump::Hearts),
            Ordering::Greater
        );
        assert_eq!(
            compare("6H 7H 8H", "6S 7S 8S", Trump::NoTrumps),
            Ordering::Equal
        );
    }

    #[test]
    fn undenufe_prefers_the_lower_sequence() {
        assert_eq!(
            compare("6S 7S 8S", "7H 8H 9H", Trump::BottomUp),
            Ordering::Greater
        );
        assert_eq!(
            compare("6S 7S 8S", "7H 8H 9H", Trump::NoTrumps),
            Ordering::Less
        );
    }

    #[test]
    fn a_run_of_nine_is_five_and_four() {
        let found = weis("6H 7H 8H 9H 10H JH QH KH AH", Trump::Spades);
        let mut values: Vec<(usize, i32)> = found
            .iter()
            .map(|weis| (weis.cards.len(), weis.value))
            .collect();
        values.sort_unstable();
        assert_eq!(values, [(4, 50), (5, 100)]);
        let five = found.iter().find(|weis| weis.cards.len() == 5).unwrap();
        assert!(
            five.cards.contains(&"AH".parse().unwrap()),
            "the five from the top"
        );
        let found = weis("6H 7H 8H 9H 10H JH QH KH", Trump::Spades);
        let mut values: Vec<i32> = found.iter().map(|weis| weis.value).collect();
        values.sort_unstable();
        assert_eq!(values, [20, 100]);
    }

    /// Forehand (seat 0, the dealer being seat 3) holds 6-7-8 of hearts (20), seat 1 a run of four spades (50), seat 2
    /// four Kings (100), seat 3 nothing.
    fn hands() -> [Vec<Card>; 4] {
        [
            cards("6H 7H 8H 10S QS 6D 9D QD AC"),
            cards("9H JH 6S 7S 8S 9S 8D JD 7C"),
            cards("KH KS KD KC 6C 8C 10C QC AD"),
            cards("10H QH AH JS AS 7D 10D 9C JC"),
        ]
    }

    fn board(trump: Trump, announcements: bool) -> GameBoard {
        GameBoard::from_schieber(
            hands(),
            SchieberContract {
                trump,
                chooser: 0,
                pushed: false,
            },
            3,
            announcements,
            SchieberRules::default(),
        )
    }

    fn play_first_trick(board: &mut GameBoard) {
        for _ in 0..4 {
            let seat = board.active_seat();
            let card = board.legal_cards(seat)[0];
            board.play(seat, card, true).unwrap();
        }
    }

    #[test]
    fn the_best_weis_team_scores_both_partners() {
        let mut board = board(Trump::NoTrumps, true);
        play_first_trick(&mut board);
        let revealed = board.revealed();
        let scored: i32 = revealed
            .iter()
            .filter(|declaration| declaration.scored)
            .flat_map(|declaration| declaration.announcements.iter())
            .map(|weis| weis.value)
            .sum();
        assert_eq!(
            scored, 120,
            "four Kings and 6-7-8 of North–South: {revealed:?}"
        );
        assert!(
            revealed
                .iter()
                .filter(|declaration| declaration.seat % 2 == 1)
                .all(|declaration| !declaration.scored)
        );
    }

    #[test]
    fn weis_off_when_announcements_are_off() {
        let mut board = board(Trump::NoTrumps, false);
        play_first_trick(&mut board);
        assert!(board.revealed().is_empty());
    }

    fn played_out(trump: Trump, seed: i64) -> Option<(usize, i32, i32)> {
        let king: Card = "KH".parse().unwrap();
        let queen: Card = "QH".parse().unwrap();
        let mut state = BiddingState::new(Variant::Schieber, 0, Box::new(SplitMix64::new(seed)));
        let holder = (0..4)
            .find(|&seat| state.hand(seat).contains(&king) && state.hand(seat).contains(&queen))?;
        let forehand = state.forehand();
        state
            .apply(forehand, AuctionDecision::Choose { trump })
            .unwrap();
        let mut board = state.into_board().unwrap();
        while board.round_result().is_none() {
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
                continue;
            }
            let seat = board.active_seat();
            let card = board.legal_cards(seat)[0];
            board.play(seat, card, false).unwrap();
        }
        let result = board.round_result().unwrap();
        Some((
            holder,
            result.north_south_belote_bonus,
            result.east_west_belote_bonus,
        ))
    }

    #[test]
    fn stoeck_scores_twenty_in_a_suit_and_not_in_obenabe() {
        let seed = (1..200)
            .find(|&seed| played_out(Trump::Hearts, seed).is_some())
            .expect("a deal with the King and Queen of hearts in one hand");
        let (holder, north_south, east_west) = played_out(Trump::Hearts, seed).unwrap();
        let expected = if holder % 2 == 0 { (20, 0) } else { (0, 20) };
        assert_eq!((north_south, east_west), expected);
        let (_, north_south, east_west) = played_out(Trump::NoTrumps, seed).unwrap();
        assert_eq!((north_south, east_west), (0, 0));
        let (_, north_south, east_west) = played_out(Trump::BottomUp, seed).unwrap();
        assert_eq!((north_south, east_west), (0, 0));
    }
}

mod scoring {
    use beelot_game::match_score::{self, MatchScore};
    use beelot_game::scoring::{self, RoundResult, RoundSummary, Totals};
    use beelot_game::{SchieberRules, Team, Trump, Variant};

    const SINGLE: SchieberRules = SchieberRules { multipliers: false };

    struct Parts {
        cards: (i32, i32),
        last_trick: (i32, i32),
        stoeck: (i32, i32),
        weis: (i32, i32),
        north_south_tricks: i32,
    }

    fn totals(parts: &Parts) -> Totals {
        Totals {
            variant: Variant::Schieber,
            north_south_declares: true,
            contract_value: 0,
            coinched: false,
            recontra: false,
            no_trumps: false,
            doublings: 0,
            north_south_jack_of_trumps: false,
            north_south_card_points: parts.cards.0,
            east_west_card_points: parts.cards.1,
            north_south_dix_de_der: parts.last_trick.0,
            east_west_dix_de_der: parts.last_trick.1,
            north_south_belote: parts.stoeck.0,
            east_west_belote: parts.stoeck.1,
            north_south_tricks: parts.north_south_tricks,
            north_south_announcements: parts.weis.0,
            east_west_announcements: parts.weis.1,
            capot_points: beelot_game::scoring::default_capot_points(),
        }
    }

    fn plain(north_south_cards: i32) -> Parts {
        Parts {
            cards: (north_south_cards, 152 - north_south_cards),
            last_trick: (5, 0),
            stoeck: (0, 0),
            weis: (0, 0),
            north_south_tricks: 5,
        }
    }

    fn scored(parts: &Parts, multiplier: i32) -> RoundResult {
        scoring::score_schieber(&totals(parts), &[], multiplier)
    }

    #[test]
    fn a_plain_deal_scores_cards_and_last_trick() {
        let result = scored(&plain(100), 1);
        assert_eq!(
            (result.north_south_awarded, result.east_west_awarded),
            (105, 52)
        );
        assert_eq!(result.north_south_awarded + result.east_west_awarded, 157);
        assert_eq!(result.capot_team, None);
    }

    #[test]
    fn match_scores_257() {
        let parts = Parts {
            north_south_tricks: 9,
            ..plain(152)
        };
        let result = scored(&parts, 1);
        assert_eq!(
            (result.north_south_awarded, result.east_west_awarded),
            (257, 0)
        );
        assert_eq!(result.capot_team, Some(Team::NorthSouth));
        let parts = Parts {
            cards: (0, 152),
            last_trick: (0, 5),
            north_south_tricks: 0,
            ..plain(0)
        };
        assert_eq!(scored(&parts, 3).east_west_awarded, 771, "257 × 3");
    }

    #[test]
    fn hearts_doubles_everything_with_multipliers() {
        let multiplier = scoring::schieber_multiplier(Trump::Hearts, SchieberRules::default());
        assert_eq!(multiplier, 2);
        let parts = Parts {
            stoeck: (20, 0),
            weis: (50, 0),
            ..plain(100)
        };
        let result = scored(&parts, multiplier);
        assert_eq!(result.north_south_awarded, 2 * (100 + 5 + 20 + 50));
        assert_eq!(result.east_west_awarded, 2 * 52);
        assert_eq!(result.north_south_belote_bonus, 20, "the parts stay raw");
        assert_eq!(result.north_south_announcements, 50);
    }

    #[test]
    fn the_multipliers_by_mode() {
        let rules = SchieberRules::default();
        let expected = [
            (Trump::Spades, 1),
            (Trump::Clubs, 1),
            (Trump::Hearts, 2),
            (Trump::Diamonds, 2),
            (Trump::NoTrumps, 3),
            (Trump::BottomUp, 4),
        ];
        for (trump, multiplier) in expected {
            assert_eq!(
                scoring::schieber_multiplier(trump, rules),
                multiplier,
                "{trump:?}"
            );
            assert_eq!(scoring::schieber_multiplier(trump, SINGLE), 1, "{trump:?}");
        }
    }

    #[test]
    fn targets_follow_the_rule_set() {
        let rules = SchieberRules::default();
        assert_eq!(
            match_score::targets_for(Variant::Schieber, rules),
            [1_500, 2_500, 3_000]
        );
        assert_eq!(
            match_score::default_target_for(Variant::Schieber, rules),
            2_500
        );
        assert_eq!(
            match_score::targets_for(Variant::Schieber, SINGLE),
            [1_000, 1_500]
        );
        assert_eq!(
            match_score::default_target_for(Variant::Schieber, SINGLE),
            1_000
        );
        assert_eq!(
            match_score::targets_for(Variant::Classic, rules),
            match_score::targets(Variant::Classic)
        );
        for target in [1_000, 1_500, 2_500, 3_000] {
            assert!(MatchScore::to(target).is_some(), "{target}");
        }
    }

    fn summary(parts: &Parts, multiplier: i32) -> RoundSummary {
        RoundSummary {
            declaring_team: Team::NorthSouth,
            trump: Trump::Spades,
            contract_value: None,
            coinched: false,
            recontra: false,
            doublings: 0,
            ends_match: false,
            multiplier: Some(multiplier),
            pushed: false,
            coiffeur: None,
            differenzler: None,
            result: scored(parts, multiplier),
        }
    }

    /// A match to 1000 where North–South have `north_south` and East–West `east_west`.
    fn match_at(north_south: i32, east_west: i32) -> MatchScore {
        let mut score = MatchScore::to(1_000).unwrap();
        let parts = Parts {
            cards: (north_south, east_west),
            last_trick: (0, 0),
            stoeck: (0, 0),
            weis: (0, 0),
            north_south_tricks: 4,
        };
        assert!(!score.record_summary(summary(&parts, 1)));
        score
    }

    #[test]
    fn stoeck_reaches_the_target_first() {
        let mut score = match_at(900, 985);
        let parts = Parts {
            cards: (140, 12),
            last_trick: (5, 0),
            stoeck: (0, 20),
            weis: (0, 0),
            north_south_tricks: 6,
        };
        assert!(score.record_summary(summary(&parts, 1)));
        assert!(score.north_south() > score.east_west());
        assert_eq!(score.winner(), Some(Team::EastWest), "Stöck counts first");
    }

    #[test]
    fn weis_before_tricks() {
        let mut score = match_at(950, 960);
        let parts = Parts {
            cards: (52, 100),
            last_trick: (0, 5),
            stoeck: (0, 0),
            weis: (50, 0),
            north_south_tricks: 3,
        };
        assert!(score.record_summary(summary(&parts, 1)));
        assert!(score.east_west() > score.north_south());
        assert_eq!(
            score.winner(),
            Some(Team::NorthSouth),
            "Weis count before tricks"
        );
    }

    #[test]
    fn tricks_only_higher_total_wins() {
        let mut score = match_at(950, 940);
        let parts = Parts {
            cards: (60, 92),
            last_trick: (0, 5),
            stoeck: (0, 0),
            weis: (0, 0),
            north_south_tricks: 3,
        };
        assert!(score.record_summary(summary(&parts, 1)));
        assert_eq!(score.winner(), Some(Team::EastWest));
    }

    #[test]
    fn an_exact_tie_goes_to_the_last_trick() {
        let mut score = match_at(950, 955);
        let parts = Parts {
            cards: (81, 71),
            last_trick: (0, 5),
            stoeck: (0, 0),
            weis: (0, 0),
            north_south_tricks: 5,
        };
        assert!(score.record_summary(summary(&parts, 1)));
        assert_eq!(score.north_south(), score.east_west());
        assert_eq!(score.winner(), Some(Team::EastWest));
    }

    #[test]
    fn an_old_round_summary_reads_with_defaults() {
        let mut json = serde_json::to_value(summary(&plain(100), 1)).unwrap();
        let object = json.as_object_mut().unwrap();
        object.remove("multiplier");
        object.remove("pushed");
        let read: RoundSummary = serde_json::from_value(json).unwrap();
        assert_eq!(read.multiplier, None);
        assert!(!read.pushed);
    }
}

mod bots {
    use beelot_game::bidding::{AuctionDecision, AuctionView, BiddingState};
    use beelot_game::bot::BotStrategy;
    use beelot_game::bot::rule_based::RuleBasedStrategy;
    use beelot_game::bot::sampling::SamplingStrategy;
    use beelot_game::bot::schieber;
    use beelot_game::match_score::MatchScore;
    use beelot_game::{SplitMix64, Trump, Variant};

    use super::cards;

    fn view(hand: &str, pushed: bool) -> AuctionView {
        let state = BiddingState::new(Variant::Schieber, 0, Box::new(SplitMix64::new(1)));
        let seat = state.forehand();
        let mut view = state.auction_view(seat);
        view.hand = cards(hand);
        view.pushed = pushed;
        view
    }

    #[test]
    fn bots_push_a_weak_hand() {
        let weak = view("8S 10S 8H 10H 8D 10D QD 8C 10C", false);
        assert_eq!(schieber::decide_auction(&weak), AuctionDecision::Pass);
        assert_eq!(
            RuleBasedStrategy::default().decide_auction(&weak),
            AuctionDecision::Pass
        );
    }

    #[test]
    fn bots_choose_their_strong_mode() {
        let trumps = view("JH 9H AH KH 10H AS 6D 7C 8C", false);
        assert_eq!(
            schieber::decide_auction(&trumps),
            AuctionDecision::Choose {
                trump: Trump::Hearts
            }
        );
        let tops = view("AS KS AH KH QH AD KD AC 10C", false);
        assert_eq!(
            schieber::decide_auction(&tops),
            AuctionDecision::Choose {
                trump: Trump::NoTrumps
            }
        );
        let bottoms = view("6S 7S 6H 7H 8H 6D 7D 6C 8C", false);
        assert_eq!(
            schieber::decide_auction(&bottoms),
            AuctionDecision::Choose {
                trump: Trump::BottomUp
            }
        );
    }

    #[test]
    fn a_bot_partner_always_chooses() {
        let weak = view("8S 10S 8H 10H 8D 10D QD 8C 10C", true);
        assert!(matches!(
            schieber::decide_auction(&weak),
            AuctionDecision::Choose { trump } if trump != Trump::AllTrumps
        ));
    }

    fn play_match(strategy: &dyn BotStrategy, seed: i64) -> MatchScore {
        let mut score = MatchScore::for_variant(Variant::Schieber);
        let mut dealer = 3;
        for deal in 0..60 {
            let mut state = BiddingState::new(
                Variant::Schieber,
                dealer,
                Box::new(SplitMix64::new(seed * 100 + deal)),
            );
            while state.completed_board().is_none() {
                let seat = state.active_seat();
                let decision = strategy.decide_auction(&state.auction_view(seat));
                state.apply(seat, decision).expect("a legal call");
            }
            let mut board = state.into_board().unwrap();
            while board.round_result().is_none() {
                if board.reviewing_completed_trick() {
                    board.continue_after_trick().unwrap();
                    continue;
                }
                let seat = board.active_seat();
                let view = board.play_view(seat);
                let card = strategy.choose_card(&view);
                assert!(view.legal_cards.contains(&card), "{card:?} in {view:?}");
                board.play(seat, card, true).expect("a legal card");
            }
            let summary = board.round_summary().unwrap();
            let total = summary.result.north_south_awarded + summary.result.east_west_awarded;
            assert!(total >= 157, "{summary:?}");
            if score.record_summary(summary) {
                return score;
            }
            dealer = (dealer + 1) % 4;
        }
        panic!("the match never ended");
    }

    #[test]
    fn bots_finish_a_schieber_match_with_legal_cards() {
        let rules = RuleBasedStrategy::default();
        for seed in 1..=20 {
            assert!(play_match(&rules, seed).winner().is_some());
        }
        let sampling = SamplingStrategy::new(1);
        for seed in 1..=3 {
            assert!(play_match(&sampling, seed).winner().is_some());
        }
    }
}

mod fixture {
    use std::fs;
    use std::path::Path;

    use beelot_game::bidding::BiddingState;
    use beelot_game::bot::BotStrategy;
    use beelot_game::bot::rule_based::RuleBasedStrategy;
    use beelot_game::{Card, SchieberRules, SplitMix64, Variant};

    const FILE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/deals-schieber.jsonl"
    );

    fn deal(seed: i64, multipliers: bool) -> BiddingState {
        BiddingState::new(Variant::Schieber, 3, Box::new(SplitMix64::new(seed)))
            .with_schieber_rules(SchieberRules { multipliers })
    }

    /// Plays seeded deals with the rule-based bots and writes them in the fixtures' format.
    /// Run with `cargo test -p beelot-game --test schieber -- --ignored record`.
    #[test]
    #[ignore = "records the fixture"]
    fn record() {
        let strategy = RuleBasedStrategy::default();
        let mut lines = Vec::new();
        for (seed, multipliers) in [(11_i64, true), (23, true), (37, false), (41, true)] {
            let mut state = deal(seed, multipliers);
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
                    "seed": seed, "variant": "SCHIEBER", "schieberRules": {"multipliers": multipliers},
                    "announcements": true, "allTrumps": false, "dealer": 3, "northSouth": "current",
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
    fn schieber_fixtures_replay() {
        let text = fs::read_to_string(Path::new(FILE)).expect("fixtures/deals-schieber.jsonl");
        let strategy = RuleBasedStrategy::default();
        let mut decisions = 0;
        let mut pushed = 0;
        for line in text.lines() {
            let recorded: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(recorded["variant"], "SCHIEBER");
            let mut state = deal(
                recorded["seed"].as_i64().unwrap(),
                recorded["schieberRules"]["multipliers"].as_bool().unwrap(),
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
                            .expect("the choosing is over")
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
            let summary = board.unwrap().round_summary().unwrap();
            pushed += usize::from(summary.pushed);
            assert_eq!(serde_json::to_value(summary).unwrap(), recorded["summary"]);
        }
        assert!(decisions > 100, "{decisions}");
        assert!(pushed > 0, "a recorded deal pushes the choice");
    }
}
