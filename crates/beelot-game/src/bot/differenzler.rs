//! The Differenzler bot (US-222): it predicts what its hand will take, then plays to take exactly that.
//!
//! Predicting: each card has a worth in points the hand can hope to win with it — the high trumps, the plain aces and
//! the cards they protect, and each trump beyond a fair share — fitted against the points the bots take in self-play.
//!
//! Playing: while short of its prediction, it takes a worthwhile trick with the cheapest card that holds it, and leads
//! its master cards. Once it has enough, or when a trick would carry it too far over, it ducks, shedding its most
//! dangerous cards on tricks it cannot win. It sees only what a player sees.

use crate::bidding::{AuctionDecision, AuctionView};
use crate::board::PlayView;
use crate::card::{Card, Rank, Seat, Suit, Trump};
use crate::differenzler::MAX_PREDICTION;
use crate::rules::{self, Ranking};

use super::memory::CardMemory;

/// The worth of the hand before the fit, in tenths of a point.
fn worth(hand: &[Card], trump: Suit, players: usize) -> i32 {
    let held = |rank: Rank, suit: Suit| hand.contains(&Card::new(rank, suit));
    let trumps = hand.iter().filter(|card| card.suit == trump).count() as i32;
    let mut worth = 0;
    for card in hand {
        worth += if card.suit == trump {
            match card.rank {
                Rank::Jack => 330,
                Rank::Nine if held(Rank::Jack, trump) || trumps >= 3 => 270,
                Rank::Nine => 150,
                Rank::Ace if trumps >= 3 => 170,
                Rank::Ace => 110,
                Rank::King | Rank::Queen if trumps >= 4 => 110,
                Rank::King | Rank::Queen | Rank::Ten => 60,
                _ if trumps >= 4 => 50,
                _ => 10,
            }
        } else {
            match card.rank {
                Rank::Ace => 150,
                Rank::King if held(Rank::Ace, card.suit) => 80,
                Rank::King => 30,
                Rank::Ten if held(Rank::Ace, card.suit) => 80,
                Rank::Queen if held(Rank::Ace, card.suit) && held(Rank::King, card.suit) => 50,
                _ => 0,
            }
        };
    }
    // Every trump beyond a fair share of the nine wins a trick that the others feed.
    let share = 9 / players as i32;
    worth + 90 * (trumps - share).max(0)
}

/// The points the seat predicts, from its own hand and the trump card everyone sees.
pub fn predict(view: &AuctionView) -> u16 {
    let trump = view
        .upturned_card
        .expect("a Differenzler deal shows its trump card")
        .suit;
    let worth = worth(&view.hand, trump, view.players);
    // Fitted on self-play: what the hand takes, in points, for its worth in tenths.
    let (offset, percent) = if view.players == 3 {
        (OFFSET_THREE, PERCENT_THREE)
    } else {
        (OFFSET_FOUR, PERCENT_FOUR)
    };
    (offset + worth * percent / 1000).clamp(0, i32::from(MAX_PREDICTION)) as u16
}

const OFFSET_THREE: i32 = 16;
const PERCENT_THREE: i32 = 59;
const OFFSET_FOUR: i32 = 5;
const PERCENT_FOUR: i32 = 76;

/// The share of the hand's worth counted on while playing, in thousandths.
const PROMISE: i32 = 70;
/// The hand is a surplus danger when it promises more than what is wanted by more than this.
const SURPLUS: i32 = -5;
/// A gain is taken while it stays under this percentage of what is wanted: 200 would be the break-even.
const CLOSER: i32 = 170;
/// A trick worth taking with a card that may be beaten: at least this much on the table, while much is still wanted.
const GAMBLE_ON_TABLE: i32 = 15;
const GAMBLE_WANTED: i32 = 20;

pub fn decide_auction(view: &AuctionView) -> AuctionDecision {
    AuctionDecision::Predict {
        points: predict(view),
    }
}

fn strength(card: Card, trump: Trump) -> i32 {
    rules::strength_in(Ranking::Jass, card, trump)
}

fn points(card: Card, trump: Trump) -> i32 {
    rules::points_in(Ranking::Jass, card, trump)
}

/// How likely a card is to take a trick: trumps above plain cards, then strength.
fn power(card: Card, trump: Trump) -> i32 {
    strength(card, trump) + if trump.is_trump(card.suit) { 20 } else { 0 }
}

/// The card with the smallest key.
fn least<K: Ord>(cards: &[Card], key: impl Fn(Card) -> K) -> Card {
    *cards
        .iter()
        .min_by_key(|&&card| key(card))
        .expect("a legal card")
}

/// The card points the seat still wants: its prediction less what it has taken.
fn wanted(view: &PlayView) -> i32 {
    let taken: i32 = view
        .tricks
        .iter()
        .filter(|trick| {
            let cards: Vec<Card> = trick.iter().map(|played| played.card).collect();
            trick[rules::winning_index_in(Ranking::Jass, &cards, view.trump)].seat == view.seat
        })
        .flatten()
        .map(|played| points(played.card, view.trump))
        .sum();
    i32::from(view.predictions[view.seat]) - taken
}

pub fn choose_card(view: &PlayView) -> Card {
    let trump = view.trump;
    let legal = &view.legal_cards;
    if legal.len() == 1 {
        return legal[0];
    }
    let wanted = wanted(view);
    let memory = CardMemory::new(view);
    // A hand that still promises far more than is wanted is a danger: its strong cards go first.
    let promised = view.trump.suit().map_or(0, |suit| {
        worth(&view.hand, suit, view.players) * PROMISE / 1000
    });
    let surplus = promised > wanted + SURPLUS;
    // Taking points brings the total closer as long as they are under twice what is wanted.
    let closer = |gain: i32| gain * 100 < CLOSER * wanted;
    let weakest = |cards: &[Card]| least(cards, |card| (power(card, trump), points(card, trump)));
    let strongest =
        |cards: &[Card]| least(cards, |card| (-power(card, trump), -points(card, trump)));
    if view.current_trick.is_empty() {
        if wanted > 0 {
            let masters: Vec<Card> = legal
                .iter()
                .copied()
                .filter(|&card| memory.master(card) && closer(points(card, trump)))
                .collect();
            if !masters.is_empty() {
                return least(&masters, |card| -points(card, trump));
            }
        }
        return weakest(legal);
    }
    let lead = view.current_trick[0].card.suit;
    let trick: Vec<Card> = view.current_trick.iter().map(|p| p.card).collect();
    let winner = trick[rules::winning_index_in(Ranking::Jass, &trick, trump)];
    let after: Vec<Seat> = (1..view.players - trick.len())
        .map(|offset| (view.seat + offset) % view.players)
        .collect();
    let on_table: i32 = trick.iter().map(|&card| points(card, trump)).sum();
    let (winning, losing): (Vec<Card>, Vec<Card>) = legal
        .iter()
        .copied()
        .partition(|&card| rules::beats_in(Ranking::Jass, card, winner, lead, trump));
    let holds = |card: Card| after.iter().all(|&seat| !memory.may_beat(seat, card, lead));
    if wanted > 0 {
        let affordable: Vec<Card> = winning
            .iter()
            .copied()
            .filter(|&card| closer(on_table + points(card, trump)))
            .collect();
        let sure: Vec<Card> = affordable.iter().copied().filter(|&c| holds(c)).collect();
        if !sure.is_empty() && on_table + points(sure[0], trump) > 0 {
            return weakest(&sure);
        }
        if !affordable.is_empty()
            && !surplus
            && wanted > GAMBLE_WANTED
            && on_table >= GAMBLE_ON_TABLE
        {
            return strongest(&affordable);
        }
    }
    if !losing.is_empty() {
        // Under the winner: shed a danger, or, when the hand holds no more than is wanted, keep it.
        return if wanted <= 0 || surplus {
            strongest(&losing)
        } else {
            weakest(&losing)
        };
    }
    if wanted <= 0 && after.is_empty() {
        // The trick is the bot's whatever it plays: lose its strongest card on it.
        return least(legal, |card| (points(card, trump), -power(card, trump)));
    }
    least(legal, |card| (points(card, trump), power(card, trump)))
}
