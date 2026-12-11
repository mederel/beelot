//! The human-like mistakes of the Relaxed bots (US-240). Each one is a typical error a learner makes
//! themselves, made on purpose by switching one rule of the bot off for one move, on a seeded draw:
//! never at random, never an illegal move. The table records the mistake with the move so the round
//! review can name it.

use serde::{Deserialize, Serialize};

use crate::rng::{RandomSource, SplitMix64};

/// A mistake a Relaxed bot makes, serialized as the code the client translates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Mistake {
    /// Plays as if the trumps still out were not counted.
    ForgotTrumpCount,
    /// Spends a trump on a trick its partner already holds.
    TrumpedPartner,
    /// Leads a ten whose ace is still out.
    UnprotectedTen,
    /// Plays low on a trick its partner will win, instead of giving points.
    HeldBackPoints,
    /// Bids or takes on a hand worth less than the bid.
    BidTooHigh,
}

/// One move in every this many that can go wrong goes wrong (tuned in the arena).
pub const MISTAKE_RATE_DENOMINATOR: u64 = 6;

/// The draw of one move: the match's style seed, the seat, the round and the seat's move in the round.
#[derive(Clone, Copy, Debug)]
pub struct Draw {
    pub seed: i64,
    pub seat: usize,
    pub round: u32,
    pub index: u32,
}

impl Draw {
    /// A fixed fold of the four fields into one seed.
    fn mixed(&self) -> i64 {
        let mut mixed = self.seed as u64;
        for part in [
            self.seat as u64,
            u64::from(self.round),
            u64::from(self.index),
        ] {
            mixed = (mixed ^ part.wrapping_add(1)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            mixed ^= mixed >> 29;
        }
        mixed as i64
    }

    /// A generator of its own for each use, so the answers do not depend on each other.
    fn stream(&self, salt: i64) -> SplitMix64 {
        SplitMix64::new(self.mixed() ^ salt)
    }

    /// Whether this move errs, one time in [`MISTAKE_RATE_DENOMINATOR`].
    pub fn errs(&self) -> bool {
        self.stream(1).next_int(MISTAKE_RATE_DENOMINATOR as i32) == 0
    }

    /// Which of `count` possible mistakes this move makes.
    pub fn pick(&self, count: usize) -> usize {
        self.stream(2).next_int(count as i32) as usize
    }

    /// How far under its estimate a bid mistake goes: 10 or 20 points.
    pub fn bid_shortfall(&self) -> i32 {
        10 * (1 + self.stream(3).next_int(2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(index: u32) -> Draw {
        Draw {
            seed: 42,
            seat: 1,
            round: 2,
            index,
        }
    }

    #[test]
    fn draw_is_deterministic() {
        assert_eq!(draw(5).errs(), draw(5).errs());
        assert_eq!(draw(5).pick(4), draw(5).pick(4));
        assert_eq!(draw(5).bid_shortfall(), draw(5).bid_shortfall());
    }

    #[test]
    fn errs_about_one_in_six() {
        let errs = (0..6000).filter(|&index| draw(index).errs()).count();
        assert!((850..=1150).contains(&errs), "{errs}");
    }

    #[test]
    fn pick_stays_in_range() {
        for count in 1..=5 {
            assert!((0..200).all(|index| draw(index).pick(count) < count));
        }
    }

    #[test]
    fn bid_shortfall_is_ten_or_twenty() {
        assert!((0..200).all(|index| matches!(draw(index).bid_shortfall(), 10 | 20)));
        assert!((0..200).any(|index| draw(index).bid_shortfall() == 10));
        assert!((0..200).any(|index| draw(index).bid_shortfall() == 20));
    }

    #[test]
    fn codes_serialize_screaming_snake_case() {
        assert_eq!(
            serde_json::to_string(&Mistake::BidTooHigh).unwrap(),
            "\"BID_TOO_HIGH\""
        );
        assert_eq!(
            serde_json::to_string(&Mistake::ForgotTrumpCount).unwrap(),
            "\"FORGOT_TRUMP_COUNT\""
        );
    }
}
