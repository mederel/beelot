pub mod announcements;
pub mod bidding;
pub mod board;
pub mod bot;
pub mod card;
pub mod coiffeur;
pub mod deck;
pub mod differenzler;
pub mod error;
pub mod jass;
pub mod match_score;
pub mod rng;
pub mod roem;
pub mod rules;
pub mod scoring;

pub use card::{
    Card, ClassicRules, DeckKind, Difficulty, Direction, KlaverjasRules, PilottaRules, Rank,
    SchieberRules, Seat, Suit, Team, Trump, Variant,
};
pub use error::GameError;
pub use rng::{RandomSource, SplitMix64, shuffle};
pub use rules::IllegalReason;

#[cfg(test)]
mod thread_safety {
    use super::{bidding::BiddingState, board::GameBoard};

    const _: fn() = || {
        fn assert_send<T: Send>() {}
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send::<BiddingState>();
        assert_send_sync::<GameBoard>();
    };
}
