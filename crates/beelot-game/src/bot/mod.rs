//! Bot players. A strategy only receives what its seat can see, so it cannot look at the other
//! hands, and strategies can be swapped without touching the rules engine.

pub mod arena;
pub(crate) mod bid_rollout;
pub mod coiffeur;
pub mod differenzler;
pub mod hand_features;
pub mod hints;
pub mod klaberjass;
pub(crate) mod memory;
pub mod mistake;
pub(crate) mod prior;
pub mod replay;
pub mod review;
pub mod rule_based;
pub mod sampling;
pub mod schieber;
pub mod solver;
pub mod strategies;
pub mod style;
pub mod turns;

use crate::bidding::{AuctionDecision, AuctionView};
use crate::board::PlayView;
use crate::card::Card;

/// How a bot bids and plays.
pub trait BotStrategy: Send + Sync {
    fn decide_auction(&self, view: &AuctionView) -> AuctionDecision;

    /// Returns one of the view's legal cards.
    fn choose_card(&self, view: &PlayView) -> Card;
}
