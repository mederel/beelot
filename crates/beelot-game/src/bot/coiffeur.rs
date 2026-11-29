//! The Coiffeur bot (US-221): Schieber's estimates, weighed by the cells still open.
//!
//! Choosing: for each open cell it estimates the best play (a suit, Obenabe, Undenufe, Slalom or Gustav with the better
//! start; a joker plays the best of them) and weighs the margin over an average hand by the cell's multiplier, so a
//! strong hand goes to a high cell and a weak one to a low cell. Forehand pushes when no play is worth enough; a partner
//! the choice was pushed to always chooses. Playing is Schieber's: the board gives each trick's mode.

use crate::bidding::{AuctionDecision, AuctionView};
use crate::card::{Card, Suit, Trump};
use crate::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurPlay, Order};

use super::schieber;

/// What an average hand makes for its team in a deal of 157.
const AVERAGE: i32 = 78;

/// What forehand's best play must be worth for it to choose rather than push.
const CHOOSE_AT: i32 = 86;

/// The tricks a Gustav plays in its first order, of nine.
const GUSTAV_FIRST: i32 = 5;

fn order_estimate(hand: &[Card], order: Order) -> i32 {
    schieber::estimate(
        hand,
        match order {
            Order::TopDown => Trump::NoTrumps,
            Order::BottomUp => Trump::BottomUp,
        },
    )
}

/// The play a cell would hold with this hand, and what it is worth out of 157.
fn best_play(hand: &[Card], cell: CoiffeurCell) -> (CoiffeurPlay, i32) {
    let top = order_estimate(hand, Order::TopDown);
    let bottom = order_estimate(hand, Order::BottomUp);
    let suit = |suit: Suit| {
        (
            CoiffeurPlay::Suit { suit },
            schieber::estimate(hand, Trump::from(suit)),
        )
    };
    let slalom = (
        CoiffeurPlay::Slalom {
            first: if top >= bottom {
                Order::TopDown
            } else {
                Order::BottomUp
            },
        },
        (top + bottom) / 2,
    );
    let gustav = |first: Order| {
        let (first_worth, then) = match first {
            Order::TopDown => (top, bottom),
            Order::BottomUp => (bottom, top),
        };
        (
            CoiffeurPlay::Gustav { first },
            (GUSTAV_FIRST * first_worth + (9 - GUSTAV_FIRST) * then) / 9,
        )
    };
    let gustav = std::cmp::max_by_key(
        gustav(Order::BottomUp),
        gustav(Order::TopDown),
        |(_, worth)| *worth,
    );
    match cell {
        CoiffeurCell::Spades => suit(Suit::Spades),
        CoiffeurCell::Clubs => suit(Suit::Clubs),
        CoiffeurCell::Diamonds => suit(Suit::Diamonds),
        CoiffeurCell::Hearts => suit(Suit::Hearts),
        CoiffeurCell::Obenabe => (CoiffeurPlay::Obenabe, top),
        CoiffeurCell::Undenufe => (CoiffeurPlay::Undenufe, bottom),
        CoiffeurCell::Slalom => slalom,
        CoiffeurCell::Gustav => gustav,
        CoiffeurCell::Joker1 | CoiffeurCell::Joker2 => Suit::ALL
            .into_iter()
            .map(suit)
            .chain([
                (CoiffeurPlay::Obenabe, top),
                (CoiffeurPlay::Undenufe, bottom),
                slalom,
                gustav,
            ])
            .max_by_key(|(_, worth)| *worth)
            .expect("plays to choose from"),
    }
}

/// The open cell the hand fits best, its play and what the play is worth.
fn best_choice(view: &AuctionView) -> Option<(CoiffeurChoice, i32)> {
    view.coiffeur_open
        .iter()
        .map(|&cell| {
            let (play, worth) = best_play(&view.hand, cell);
            (
                CoiffeurChoice { cell, play },
                worth,
                (worth - AVERAGE) * cell.multiplier(),
            )
        })
        .max_by_key(|&(_, _, weighed)| weighed)
        .map(|(choice, worth, _)| (choice, worth))
}

/// Forehand chooses its best cell when its play is worth enough and pushes otherwise; a partner the choice was pushed
/// to always chooses.
pub fn decide_auction(view: &AuctionView) -> AuctionDecision {
    match best_choice(view) {
        Some((choice, worth)) if view.pushed || worth >= CHOOSE_AT => {
            AuctionDecision::ChooseCoiffeur { choice }
        }
        Some(_) => AuctionDecision::Pass,
        None => unreachable!("the choosing seat's team has an open cell"),
    }
}
