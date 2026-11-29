//! The Schieber bot (US-220): a short heuristic on the Jass card order, with the bots' card memory.
//!
//! Choosing: it estimates what its team makes in each of the six modes, weighs the margin by the mode's multiplier, and
//! as forehand pushes the choice to its partner when no mode is worth enough; a partner the choice was pushed to always
//! chooses. Playing: it leads its master trump while choosing and the opponents may hold trumps, else a master, else
//! its cheapest card; it gives points to a trick its partner holds, wins a trick with its cheapest sure card, and
//! otherwise gives up its cheapest card. The sampling bot and its solver stay out of it: they count 32 cards.

use std::cmp::Ordering;

use crate::bidding::{AuctionDecision, AuctionView};
use crate::board::PlayView;
use crate::card::{Card, Rank, Seat, Suit, Trump};
use crate::rules::{self, Ranking};
use crate::scoring;

use super::memory::CardMemory;

/// The six modes a Schieber chooser may name.
const MODES: [Trump; 6] = [
    Trump::Spades,
    Trump::Hearts,
    Trump::Diamonds,
    Trump::Clubs,
    Trump::NoTrumps,
    Trump::BottomUp,
];

/// The points of the 157 a deal holds that a team leaves to the other.
const DEAL_POINTS: i32 = 157;

/// What forehand's best mode must be worth for it to choose rather than push.
const CHOOSE_AT: i32 = 86;

/// The points a hand expects its team to make in the mode, out of 157.
pub fn estimate(hand: &[Card], mode: Trump) -> i32 {
    match mode {
        Trump::NoTrumps => {
            20 + Suit::ALL
                .into_iter()
                .map(|suit| top_down(hand, suit, false))
                .sum::<i32>()
        }
        Trump::BottomUp => {
            20 + Suit::ALL
                .into_iter()
                .map(|suit| top_down(hand, suit, true))
                .sum::<i32>()
        }
        Trump::AllTrumps => 0,
        suit => trump_estimate(hand, suit.suit().expect("a suit mode")),
    }
}

/// A suit in Obenabe (or, `bottom_up`, in Undenufe, where the 6 ranks as the Ace, the 7 as the King, the 8 as the
/// Queen): its Ace is a trick, a King or Queen counts behind its betters, and the Ace's long suit runs.
fn top_down(hand: &[Card], suit: Suit, bottom_up: bool) -> i32 {
    let ranks = if bottom_up {
        [Rank::Six, Rank::Seven, Rank::Eight]
    } else {
        [Rank::Ace, Rank::King, Rank::Queen]
    };
    let holds = |rank: Rank| hand.contains(&Card::new(rank, suit));
    let length = hand.iter().filter(|card| card.suit == suit).count() as i32;
    let mut value = 0;
    if holds(ranks[0]) {
        value += 18 + 6 * (length - 3).max(0);
        if holds(ranks[1]) {
            value += 10;
            if holds(ranks[2]) {
                value += 6;
            }
        }
        if holds(Rank::Ten) {
            value += 6;
        }
    } else if holds(ranks[1]) {
        value += 2;
    }
    value
}

fn trump_estimate(hand: &[Card], trump: Suit) -> i32 {
    let holds = |rank: Rank, suit: Suit| hand.contains(&Card::new(rank, suit));
    let trumps = hand.iter().filter(|card| card.suit == trump).count() as i32;
    let mut value = 20 + 6 * trumps + 8 * (trumps - 3).max(0);
    if holds(Rank::Jack, trump) {
        value += 22;
    }
    if holds(Rank::Nine, trump) {
        value += 14 + if holds(Rank::Jack, trump) { 4 } else { 0 };
    }
    if holds(Rank::Ace, trump) {
        value += 8;
    }
    if holds(Rank::King, trump) {
        value += 3;
    }
    for suit in Suit::ALL.into_iter().filter(|&suit| suit != trump) {
        if holds(Rank::Ace, suit) {
            value += 9;
            if holds(Rank::King, suit) {
                value += 4;
            }
            if holds(Rank::Ten, suit) {
                value += 3;
            }
        }
    }
    value
}

/// The mode the hand prefers, and what it is worth.
fn best_mode(view: &AuctionView) -> (Trump, i32) {
    MODES
        .into_iter()
        .map(|mode| {
            let worth = estimate(&view.hand, mode);
            let multiplier = scoring::schieber_multiplier(mode, view.schieber_rules);
            (mode, worth, (2 * worth - DEAL_POINTS) * multiplier)
        })
        .max_by_key(|&(_, _, weighed)| weighed)
        .map(|(mode, worth, _)| (mode, worth))
        .expect("six modes")
}

/// Forehand chooses its best mode when it is worth enough and pushes otherwise; a partner the choice was pushed to
/// always chooses.
pub fn decide_auction(view: &AuctionView) -> AuctionDecision {
    let (mode, worth) = best_mode(view);
    if view.pushed || worth >= CHOOSE_AT {
        AuctionDecision::Choose { trump: mode }
    } else {
        AuctionDecision::Pass
    }
}

fn strength(card: Card, trump: Trump) -> i32 {
    rules::strength_in(Ranking::Jass, card, trump)
}

fn points(card: Card, trump: Trump) -> i32 {
    rules::points_in(Ranking::Jass, card, trump)
}

/// Cheapest first: plain cards before trumps, then fewer points, then the weaker card.
fn cheapness(trump: Trump) -> impl Fn(&Card, &Card) -> Ordering {
    move |a, b| {
        trump
            .is_trump(a.suit)
            .cmp(&trump.is_trump(b.suit))
            .then(points(*a, trump).cmp(&points(*b, trump)))
            .then(strength(*a, trump).cmp(&strength(*b, trump)))
    }
}

fn cheapest(cards: &[Card], trump: Trump) -> Card {
    *cards
        .iter()
        .min_by(|a, b| cheapness(trump)(a, b))
        .expect("a legal card")
}

pub fn choose_card(view: &PlayView) -> Card {
    let trump = view.trump;
    let legal = &view.legal_cards;
    if legal.len() == 1 {
        return legal[0];
    }
    let memory = CardMemory::new(view);
    if view.current_trick.is_empty() {
        return lead(view, &memory);
    }
    let lead_suit = view.current_trick[0].card.suit;
    let trick: Vec<Card> = view
        .current_trick
        .iter()
        .map(|played| played.card)
        .collect();
    let winner = view.current_trick[rules::winning_index_in(Ranking::Jass, &trick, trump)];
    let after: Vec<Seat> = (1..4 - view.current_trick.len())
        .map(|offset| (view.seat + offset) % 4)
        .collect();
    let holds = |card: Card| {
        after
            .iter()
            .all(|&seat| !memory.may_beat(seat, card, lead_suit))
    };
    let trick_points: i32 = trick.iter().map(|card| points(*card, trump)).sum();
    if winner.seat % 2 == view.seat % 2 && holds(winner.card) {
        let gifts: Vec<Card> = legal
            .iter()
            .copied()
            .filter(|card| !trump.is_trump(card.suit) && !memory.master(*card))
            .collect();
        return gifts
            .iter()
            .copied()
            .max_by_key(|card| (points(*card, trump), -strength(*card, trump)))
            .unwrap_or_else(|| cheapest(legal, trump));
    }
    let winning: Vec<Card> = legal
        .iter()
        .copied()
        .filter(|card| rules::beats_in(Ranking::Jass, *card, winner.card, lead_suit, trump))
        .collect();
    let sure: Vec<Card> = winning
        .iter()
        .copied()
        .filter(|card| holds(*card))
        .collect();
    let worth_a_trump = trick_points >= 10;
    let usable = |cards: &[Card]| -> Vec<Card> {
        cards
            .iter()
            .copied()
            .filter(|card| worth_a_trump || !trump.is_trump(card.suit) || trump.is_trump(lead_suit))
            .collect()
    };
    let sure = usable(&sure);
    if !sure.is_empty() {
        return *sure
            .iter()
            .min_by(|a, b| {
                strength(**a, trump)
                    .cmp(&strength(**b, trump))
                    .then(points(**a, trump).cmp(&points(**b, trump)))
            })
            .expect("a sure card");
    }
    cheapest(legal, trump)
}

fn lead(view: &PlayView, memory: &CardMemory) -> Card {
    let trump = view.trump;
    let legal = &view.legal_cards;
    let opponents_trumps = [(view.seat + 1) % 4, (view.seat + 3) % 4]
        .into_iter()
        .any(|seat| memory.may_hold_trump(seat));
    if view.declaring() && opponents_trumps {
        let master_trump = legal
            .iter()
            .copied()
            .filter(|card| trump.is_trump(card.suit) && memory.master(*card))
            .max_by_key(|card| strength(*card, trump));
        if let Some(card) = master_trump {
            return card;
        }
    }
    let masters: Vec<Card> = legal
        .iter()
        .copied()
        .filter(|card| !trump.is_trump(card.suit) && memory.master(*card))
        .collect();
    if let Some(card) = masters
        .iter()
        .copied()
        .max_by_key(|card| points(*card, trump))
    {
        return card;
    }
    cheapest(legal, trump)
}
