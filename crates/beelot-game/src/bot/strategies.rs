//! The strategy each difficulty level plays: Relaxed bots follow the hand-written rules, and
//! Challenging bots search sampled deals before playing a card (US-056). Each comes in three
//! playing styles (US-239); the balanced one is the level's own strategy.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::LazyLock;

use super::BotStrategy;
use super::mistake::MistakeStrategy;
use super::rule_based::RuleBasedStrategy;
use super::sampling::SamplingStrategy;
use super::style::Style;
use crate::card::Difficulty;

static UNBOUNDED_CHALLENGING: LazyLock<SamplingStrategy> =
    LazyLock::new(|| SamplingStrategy::with_settings(1, 50, None, 3).with_learned_bidding());

/// The Challenging bot with a fixed number of samples and no time budget, so its decisions depend only on the seed and
/// the position, not on the speed of the machine or its load. Replay tests use it; the game never does.
pub fn unbounded_challenging() -> &'static dyn BotStrategy {
    &*UNBOUNDED_CHALLENGING
}

static RELAXED: LazyLock<RuleBasedStrategy> =
    LazyLock::new(|| RuleBasedStrategy::new().with_learned_bidding());
static CHALLENGING: LazyLock<SamplingStrategy> =
    LazyLock::new(|| SamplingStrategy::new(random_seed()).with_learned_bidding());

static RELAXED_CAUTIOUS: LazyLock<RuleBasedStrategy> = LazyLock::new(|| {
    RuleBasedStrategy::new()
        .with_style(Style::Cautious)
        .with_learned_bidding()
});
static RELAXED_AGGRESSIVE: LazyLock<RuleBasedStrategy> = LazyLock::new(|| {
    RuleBasedStrategy::new()
        .with_style(Style::Aggressive)
        .with_learned_bidding()
});
static CHALLENGING_CAUTIOUS: LazyLock<SamplingStrategy> = LazyLock::new(|| {
    SamplingStrategy::new(random_seed())
        .with_style(Style::Cautious)
        .with_learned_bidding()
});
static CHALLENGING_AGGRESSIVE: LazyLock<SamplingStrategy> = LazyLock::new(|| {
    SamplingStrategy::new(random_seed())
        .with_style(Style::Aggressive)
        .with_learned_bidding()
});

/// A seed drawn from the operating system: the standard library keys each `RandomState` with
/// random bits, so hashing nothing with it gives a random number.
fn random_seed() -> i64 {
    RandomState::new().build_hasher().finish() as i64
}

pub fn for_difficulty(difficulty: Difficulty) -> &'static dyn BotStrategy {
    match difficulty {
        Difficulty::Relaxed => &*RELAXED,
        Difficulty::Challenging => &*CHALLENGING,
    }
}

/// The strategy of a difficulty level in a playing style.
pub fn styled(difficulty: Difficulty, style: Style) -> &'static dyn BotStrategy {
    match (difficulty, style) {
        (_, Style::Balanced) => for_difficulty(difficulty),
        (Difficulty::Relaxed, Style::Cautious) => &*RELAXED_CAUTIOUS,
        (Difficulty::Relaxed, Style::Aggressive) => &*RELAXED_AGGRESSIVE,
        (Difficulty::Challenging, Style::Cautious) => &*CHALLENGING_CAUTIOUS,
        (Difficulty::Challenging, Style::Aggressive) => &*CHALLENGING_AGGRESSIVE,
    }
}

static MISTAKEN: LazyLock<[MistakeStrategy; 3]> =
    LazyLock::new(|| Style::ALL.map(MistakeStrategy::new));

/// The Relaxed bot in a style that makes the mistakes of US-240.
pub fn mistaken(style: Style) -> &'static MistakeStrategy {
    let index = Style::ALL.iter().position(|&one| one == style).unwrap_or(1);
    &MISTAKEN[index]
}

/// Bots at private and public tables play at the Challenging level.
pub fn for_tables() -> &'static dyn BotStrategy {
    for_difficulty(Difficulty::Challenging)
}

#[cfg(test)]
mod tests {
    //! Tests of the difficulty-to-strategy mapping.

    use std::ptr;

    use super::*;

    #[test]
    fn each_difficulty_has_its_own_strategy() {
        assert!(!ptr::addr_eq(
            for_difficulty(Difficulty::Relaxed),
            for_difficulty(Difficulty::Challenging)
        ));
    }

    #[test]
    fn relaxed_bots_follow_the_rules_and_challenging_bots_search() {
        let relaxed: &dyn BotStrategy = &*RELAXED;
        let challenging: &dyn BotStrategy = &*CHALLENGING;

        assert!(ptr::addr_eq(for_difficulty(Difficulty::Relaxed), relaxed));
        assert!(ptr::addr_eq(
            for_difficulty(Difficulty::Challenging),
            challenging
        ));
    }

    #[test]
    fn relaxed_bots_bid_by_the_learned_evaluation_in_every_style() {
        use crate::bidding::BiddingState;
        use crate::card::Variant;
        use crate::rng::SplitMix64;

        for style in Style::ALL {
            let learned = RuleBasedStrategy::new()
                .with_style(style)
                .with_learned_bidding();
            let rules = RuleBasedStrategy::new().with_style(style);
            let mut differing = 0;
            for seed in 0..200 {
                let bidding =
                    BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(seed)));
                let view = bidding.auction_view(bidding.active_seat());
                let shipped = styled(Difficulty::Relaxed, style).decide_auction(&view);
                assert_eq!(shipped, learned.decide_auction(&view), "{style:?} {seed}");
                differing += usize::from(shipped != rules.decide_auction(&view));
            }
            assert!(differing > 0, "{style:?} bids as the rules do");
        }
    }

    #[test]
    fn challenging_bots_bid_with_the_learned_evaluation_in_every_style() {
        assert!(CHALLENGING.learned_bidding());
        assert!(CHALLENGING_CAUTIOUS.learned_bidding());
        assert!(CHALLENGING_AGGRESSIVE.learned_bidding());
    }

    #[test]
    fn the_balanced_style_is_the_difficultys_own_strategy() {
        let difficulties = [Difficulty::Relaxed, Difficulty::Challenging];
        let mut all = Vec::new();
        for difficulty in difficulties {
            assert!(ptr::addr_eq(
                styled(difficulty, Style::Balanced),
                for_difficulty(difficulty)
            ));
            all.extend(Style::ALL.map(|style| styled(difficulty, style)));
        }
        for (index, &first) in all.iter().enumerate() {
            for &second in &all[index + 1..] {
                assert!(!ptr::addr_eq(first, second));
            }
        }
    }

    #[test]
    fn tables_use_the_challenging_strategy() {
        assert!(ptr::addr_eq(
            for_tables(),
            for_difficulty(Difficulty::Challenging)
        ));
    }
}
