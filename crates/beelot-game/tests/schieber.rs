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
