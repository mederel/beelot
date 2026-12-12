//! The playing style of a bot (US-239): cautious, balanced or aggressive. A style only sets how
//! much risk the bot takes; the balanced one is the bot as it plays without styles. Players are
//! never told a bot's style.

use super::bid_rollout::BID_MARGIN;
use super::rule_based::{
    ALL_TRUMPS_MARGIN, BIDDING_MARGIN, COINCHE_MARGIN, LOW_VALUE_TRICK, TAKING_THRESHOLD,
};
use crate::rng::{RandomSource, SplitMix64};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    Cautious,
    #[default]
    Balanced,
    Aggressive,
}

impl Style {
    pub const ALL: [Style; 3] = [Style::Cautious, Style::Balanced, Style::Aggressive];

    /// The styles of the four seats of a match, each drawn on its own from the seed.
    pub fn of_seats(seed: i64) -> [Style; 4] {
        let mut random = SplitMix64::new(seed);
        std::array::from_fn(|_| Self::ALL[random.next_int(3) as usize])
    }

    fn pick<T>(self, cautious: T, balanced: T, aggressive: T) -> T {
        match self {
            Style::Cautious => cautious,
            Style::Balanced => balanced,
            Style::Aggressive => aggressive,
        }
    }

    /// The hand score a Classic bot needs to take.
    pub fn taking_threshold(self) -> i32 {
        self.pick(7, TAKING_THRESHOLD, 5)
    }

    /// What a Contrée bot takes off its estimate of a suit contract before bidding.
    pub fn bidding_margin(self) -> i32 {
        self.pick(18, BIDDING_MARGIN, 10)
    }

    /// How many points the learned bid evaluation must find a bid worth over letting the auction
    /// go (US-241), in score points. The model overrates its best bid, as the best of many noisy
    /// estimates, so even the balanced bot asks for 40 points (fitted in the arena).
    pub fn learned_margin(self) -> f64 {
        self.pick(50.0, 40.0, 32.0)
    }

    /// The same for all trumps and no trumps.
    pub fn all_trumps_margin(self) -> i32 {
        self.pick(28, ALL_TRUMPS_MARGIN, 20)
    }

    /// How far above the points that defeat a contract the defence must expect to be to
    /// coinche it.
    pub fn coinche_margin(self) -> i32 {
        self.pick(4, COINCHE_MARGIN, -8)
    }

    /// The same for the Challenging bot, which bids more than the rules when aggressive and
    /// loses points if it coinches as boldly too.
    pub fn search_coinche_margin(self) -> i32 {
        self.pick(self.coinche_margin(), self.coinche_margin(), -7)
    }

    /// The bot keeps its jack and nine of trumps rather than win a trick worth less than this.
    pub fn low_value_trick(self) -> i32 {
        self.pick(20, LOW_VALUE_TRICK, 10)
    }

    /// How much a rolled-out bid must beat letting the auction go by.
    pub fn rollout_margin(self) -> f64 {
        self.pick(30.0, BID_MARGIN, -12.0)
    }

    /// The weight of a card's spread of scores in the search: negative prefers the steadier card.
    pub fn risk_weight(self) -> f64 {
        self.pick(-0.15, 0.0, 0.15)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_styles() {
        assert_eq!(Style::of_seats(5), Style::of_seats(5));
    }

    #[test]
    fn every_style_is_drawn_at_every_seat() {
        for seat in 0..4 {
            for style in [Style::Cautious, Style::Balanced, Style::Aggressive] {
                assert!(
                    (0..300).any(|seed| Style::of_seats(seed)[seat] == style),
                    "{style:?} at seat {seat}"
                );
            }
        }
    }
}
