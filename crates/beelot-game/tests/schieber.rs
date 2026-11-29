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
