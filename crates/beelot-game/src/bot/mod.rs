//! Bot players. A strategy only receives what its seat can see, so it cannot look at the other
//! hands, and strategies can be swapped without touching the rules engine.

pub mod arena;
pub mod bid_model;
pub mod bid_rollout;
pub mod coiffeur;
pub mod differenzler;
pub mod hand_features;
pub mod hints;
pub mod klaberjass;
pub mod load;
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

    /// The call, with the mistake the bot made on purpose when it made one (US-240). Bots that never
    /// err decide as [`decide_auction`](Self::decide_auction) does.
    fn decide_auction_noted(
        &self,
        view: &AuctionView,
        _draw: &mistake::Draw,
    ) -> (AuctionDecision, Option<mistake::Mistake>) {
        (self.decide_auction(view), None)
    }

    /// The card, with the mistake the bot made on purpose when it made one (US-240).
    fn choose_card_noted(
        &self,
        view: &PlayView,
        _draw: &mistake::Draw,
    ) -> (Card, Option<mistake::Mistake>) {
        (self.choose_card(view), None)
    }
}
