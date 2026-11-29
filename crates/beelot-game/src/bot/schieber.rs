//! The bot of Schieber Jass (US-220): a short heuristic. In the auction it names the contract its hand
//! supports best, or schiebt when the hand is too weak to commit — unless it has been schoben to, in which
//! case it must name one. In the play it leads its strongest card on the declaring team and its weakest
//! elsewhere, wins a trick with its cheapest winning card, and otherwise gives up its cheapest card. The
//! four-seat bots' memory, sampling and solver stay out of it: they count 32 cards and eight tricks.

use crate::bidding::{AuctionDecision, AuctionView};
use crate::board::PlayView;
use crate::card::{Card, Rank, Trump, Variant};
use crate::rules;

/// What a hand is worth under the given contract: its card points plus a bonus for the high cards'
/// strength, a bonus for trump length in a suit contract, and a bonus for side aces.
fn worth(hand: &[Card], contract: Trump) -> i32 {
    let points_strength: i32 = hand
        .iter()
        .map(|card| rules::points(*card, contract) + rules::strength(*card, contract))
        .sum();
    let trumps = hand
        .iter()
        .filter(|card| contract.is_trump(card.suit))
        .count();
    let length_bonus = if contract.suit_contract() {
        8 * (trumps as i32 - 2).max(0)
    } else {
        0
    };
    let side_aces = hand
        .iter()
        .filter(|card| !contract.is_trump(card.suit) && card.rank == Rank::Ace)
        .count();
    points_strength + length_bonus + 4 * side_aces as i32
}

/// A hand strong enough to name a contract instead of schieben.
const NAME_AT: i32 = 150;

/// The contracts this view may name: the suits, and Obenabe and Undenufe when the table allows them.
fn contracts(view: &AuctionView) -> Vec<Trump> {
    Trump::SCHIEBER_CONTRACTS
        .into_iter()
        .filter(|trump| view.obenabe_undenufe || !matches!(trump, Trump::Obenabe | Trump::Undenufe))
        .collect()
}

pub fn decide_auction(view: &AuctionView) -> AuctionDecision {
    debug_assert_eq!(view.variant, Variant::Schieber);
    let best = contracts(view)
        .into_iter()
        .map(|trump| (worth(&view.hand, trump), trump))
        .max_by_key(|(value, _)| *value);
    match best {
        // Schoben to: the partner must name a contract, whatever the hand.
        _ if view.schoben => AuctionDecision::Contract {
            trump: best.map(|(_, trump)| trump).unwrap_or(Trump::Clubs),
        },
        Some((value, trump)) if value >= NAME_AT => AuctionDecision::Contract { trump },
        _ => AuctionDecision::Schieben,
    }
}

pub fn choose_card(view: &PlayView) -> Card {
    let trump = view.trump;
    let legal = &view.legal_cards;
    let cheapest = |cards: &[Card]| -> Card {
        *cards
            .iter()
            .min_by_key(|card| (rules::points(**card, trump), rules::strength(**card, trump)))
            .expect("a legal card")
    };
    let Some(led) = view.current_trick.first() else {
        // Leading: cash the strongest card when declaring, lead low when defending.
        return if view.declaring() {
            *legal
                .iter()
                .max_by_key(|card| (rules::points(**card, trump), rules::strength(**card, trump)))
                .expect("a legal card")
        } else {
            cheapest(legal)
        };
    };
    let trick: Vec<Card> = view
        .current_trick
        .iter()
        .map(|played| played.card)
        .collect();
    let winner = trick[rules::winning_index(&trick, trump)];
    let winners: Vec<Card> = legal
        .iter()
        .copied()
        .filter(|card| rules::beats(*card, winner, led.card.suit, trump))
        .collect();
    winners
        .iter()
        .copied()
        .min_by_key(|card| (rules::strength(*card, trump), rules::points(*card, trump)))
        .unwrap_or_else(|| cheapest(legal))
}
