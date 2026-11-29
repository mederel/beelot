//! The card order, points and play rules of the Jass games (US-220): Schieber now, Coiffeur and Differenzler later.
//! Sources: Pagat's Schieber and Swiss Jass pages (see `docs/superpowers/specs/2026-11-29-schieber-design.md`).
//!
//! Unlike Belote, the 10 ranks below the Queen; Obenabe is [`Trump::NoTrumps`] (Ace high) and Undenufe
//! [`Trump::BottomUp`] (Six high), where each 8 is worth 8 points.

use crate::card::{Card, Rank, Suit, Trump};
use crate::rules::IllegalReason;

/// Trumps, lowest first: the Jack (Puur) and the Nine (Näll) on top.
const TRUMP_ORDER: [Rank; 9] = [
    Rank::Six,
    Rank::Seven,
    Rank::Eight,
    Rank::Ten,
    Rank::Queen,
    Rank::King,
    Rank::Ace,
    Rank::Nine,
    Rank::Jack,
];

/// Plain suits and Obenabe, lowest first; Undenufe reverses it.
const PLAIN_ORDER: [Rank; 9] = [
    Rank::Six,
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
    Rank::Ace,
];

/// The card's rank within its suit: a higher value beats a lower one of the same suit.
pub fn strength(card: Card, trump: Trump) -> i32 {
    let position = |order: &[Rank]| {
        order
            .iter()
            .position(|&rank| rank == card.rank)
            .map_or(-1, |index| index as i32)
    };
    if trump.is_trump(card.suit) {
        position(&TRUMP_ORDER)
    } else if trump == Trump::BottomUp {
        PLAIN_ORDER.len() as i32 - 1 - position(&PLAIN_ORDER)
    } else {
        position(&PLAIN_ORDER)
    }
}

/// The card's points: 152 in the cards in every mode, the last trick adding 5.
pub fn points(card: Card, trump: Trump) -> i32 {
    let is_trump = trump.is_trump(card.suit);
    let no_trumps = matches!(trump, Trump::NoTrumps | Trump::BottomUp);
    match card.rank {
        Rank::Jack if is_trump => 20,
        Rank::Nine if is_trump => 14,
        Rank::Ace => 11,
        Rank::Ten => 10,
        Rank::King => 4,
        Rank::Queen => 3,
        Rank::Jack => 2,
        Rank::Eight if no_trumps => 8,
        _ => 0,
    }
}

/// Whether the contender beats the card currently winning a trick led in the given suit.
pub fn beats(contender: Card, winner: Card, lead: Suit, trump: Trump) -> bool {
    if contender.suit == winner.suit {
        return strength(contender, trump) > strength(winner, trump);
    }
    if !trump.suit_contract() {
        return false;
    }
    trump.is_trump(contender.suit) || (!trump.is_trump(winner.suit) && contender.suit == lead)
}

/// The position, in play order, of the card winning the given non-empty trick.
pub fn winning_index(trick: &[Card], trump: Trump) -> usize {
    let lead = trick[0].suit;
    let mut winner = 0;
    for index in 1..trick.len() {
        if beats(trick[index], trick[winner], lead, trump) {
            winner = index;
        }
    }
    winner
}

/// The cards of the hand that may be played on the trick, in hand order.
///
/// - A player must follow the suit led, but may always trump instead.
/// - Trumps led must be followed with a trump, with no duty to overtrump, except that the Jack of trumps (Puur) need
///   not be played when it is the hand's only trump.
/// - When a plain suit is led and trumped, a lower trump than the highest in the trick may not be played, unless the
///   hand holds nothing but trumps.
/// - In Obenabe and Undenufe, a player must follow, and otherwise plays any card.
pub fn legal_cards(hand: &[Card], trick: &[Card], trump: Trump) -> Vec<Card> {
    legal_cards_with(hand, trick, trump, false)
}

/// [`legal_cards`]; with `free_undertrump` (Differenzler, US-222), a player holding no card of the plain suit led may
/// play a lower trump whatever else they hold.
pub fn legal_cards_with(
    hand: &[Card],
    trick: &[Card],
    trump: Trump,
    free_undertrump: bool,
) -> Vec<Card> {
    let Some(first) = trick.first() else {
        return hand.to_vec();
    };
    let lead = first.suit;
    let of_suit = |suit: Suit| -> Vec<Card> {
        hand.iter()
            .copied()
            .filter(|card| card.suit == suit)
            .collect()
    };
    let Some(trump_suit) = trump.suit() else {
        let followed = of_suit(lead);
        return if followed.is_empty() {
            hand.to_vec()
        } else {
            followed
        };
    };
    let trumps = of_suit(trump_suit);
    if lead == trump_suit {
        let only_the_puur = trumps.len() == 1 && trumps[0].rank == Rank::Jack;
        return if trumps.is_empty() || only_the_puur {
            hand.to_vec()
        } else {
            trumps
        };
    }
    if trumps.len() == hand.len() {
        return hand.to_vec();
    }
    let highest_trump = trick
        .iter()
        .filter(|card| card.suit == trump_suit)
        .map(|&card| strength(card, trump))
        .max();
    let allowed_trump =
        |card: &Card| highest_trump.is_none_or(|highest| strength(*card, trump) > highest);
    let followed = of_suit(lead);
    let any_trump = free_undertrump && followed.is_empty();
    hand.iter()
        .copied()
        .filter(|card| {
            if card.suit == trump_suit {
                any_trump || allowed_trump(card)
            } else {
                followed.is_empty() || card.suit == lead
            }
        })
        .collect()
}

/// Why `card` is not among the [`legal_cards`] of the hand on the trick, or `None` when it may be played.
pub fn illegal_reason(
    hand: &[Card],
    trick: &[Card],
    trump: Trump,
    card: Card,
) -> Option<IllegalReason> {
    illegal_reason_with(hand, trick, trump, false, card)
}

/// [`illegal_reason`] for [`legal_cards_with`].
pub fn illegal_reason_with(
    hand: &[Card],
    trick: &[Card],
    trump: Trump,
    free_undertrump: bool,
    card: Card,
) -> Option<IllegalReason> {
    if legal_cards_with(hand, trick, trump, free_undertrump).contains(&card) {
        return None;
    }
    let lead = trick.first()?.suit;
    if trump.is_trump(card.suit) && !trump.is_trump(lead) {
        return Some(IllegalReason::MayNotUndertrump);
    }
    Some(IllegalReason::MustFollow(lead))
}
