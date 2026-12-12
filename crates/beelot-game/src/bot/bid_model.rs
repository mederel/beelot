//! The learned bid evaluation (US-241): a small model trained in the arena on bot self-play that
//! predicts the expected score of a Contrée bid, or of letting the auction go. The weights are
//! embedded in the binary (`bid_model.json`), so nothing is loaded at run time.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::bidding::AuctionView;
use crate::card::{Rank, Suit, Trump};

/// The version of [`encode`]'s inputs; a model trained on other inputs is not used.
pub const INPUTS_VERSION: u32 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum BidModelError {
    Json,
    InputsVersion(u32),
    Shape,
}

#[derive(Debug, Deserialize)]
struct Layer {
    weights: Vec<Vec<f32>>,
    bias: Vec<f32>,
}

/// A feed-forward network with ReLU between its layers and a linear output; one layer is a linear
/// model.
#[derive(Debug, Deserialize)]
pub struct BidModel {
    inputs_version: u32,
    #[allow(dead_code)]
    seed: u64,
    layers: Vec<Layer>,
}

/// The width of [`encode`]'s output.
pub const INPUTS: usize = 45;

const MAX_LEVEL: f32 = 160.0;

impl BidModel {
    /// Reads a model, rejecting a file whose inputs are not [`INPUTS_VERSION`]'s or whose layers do
    /// not chain into a single output.
    pub fn from_json(json: &str) -> Result<BidModel, BidModelError> {
        let model: BidModel = serde_json::from_str(json).map_err(|_| BidModelError::Json)?;
        if model.inputs_version != INPUTS_VERSION {
            return Err(BidModelError::InputsVersion(model.inputs_version));
        }
        let mut width = None;
        for layer in &model.layers {
            let inputs = layer.weights.first().map_or(0, Vec::len);
            let regular = layer.weights.iter().all(|row| row.len() == inputs);
            let chained = width.is_none_or(|previous| previous == inputs);
            if inputs == 0 || !regular || layer.bias.len() != layer.weights.len() || !chained {
                return Err(BidModelError::Shape);
            }
            width = Some(layer.weights.len());
        }
        if width != Some(1) {
            return Err(BidModelError::Shape);
        }
        Ok(model)
    }

    /// Whether the model reads the inputs [`encode`] writes.
    pub fn fits(&self) -> bool {
        self.layers[0].weights[0].len() == INPUTS
    }

    /// The model shipped in the binary, or `None` when it is unusable: the bots then bid by the
    /// rules.
    pub fn embedded() -> Option<&'static BidModel> {
        static MODEL: OnceLock<Option<BidModel>> = OnceLock::new();
        MODEL
            .get_or_init(|| {
                BidModel::from_json(include_str!("bid_model.json"))
                    .ok()
                    .filter(|model| model.fits())
            })
            .as_ref()
    }

    /// The model's output for the inputs. The inputs must be as wide as the first layer.
    pub fn predict(&self, inputs: &[f32]) -> f32 {
        let mut activations = inputs.to_vec();
        let last = self.layers.len() - 1;
        for (index, layer) in self.layers.iter().enumerate() {
            activations = layer
                .weights
                .iter()
                .zip(&layer.bias)
                .map(|(row, bias)| {
                    let sum = bias
                        + row
                            .iter()
                            .zip(&activations)
                            .map(|(w, x)| w * x)
                            .sum::<f32>();
                    if index == last { sum } else { sum.max(0.0) }
                })
                .collect();
        }
        activations[0]
    }

    /// The expected score of the view's team for bidding `level` in `trump`.
    pub fn value(&self, view: &AuctionView, trump: Trump, level: i32) -> f64 {
        f64::from(self.predict(&encode(view, trump, level)))
    }

    /// The expected score of the view's team for letting the auction go: the inputs of level 0,
    /// in the current contract's trump (clubs when nobody has bid).
    pub fn pass_value(&self, view: &AuctionView) -> f64 {
        self.value(view, view.highest_bid_suit.unwrap_or(Trump::Clubs), 0)
    }
}

/// A linear model for tests: the weights at the given inputs, and a bias.
#[cfg(test)]
pub(crate) fn test_linear(weights: &[(usize, f32)], bias: f32) -> &'static BidModel {
    let mut row = vec![0.0f32; INPUTS];
    for &(input, weight) in weights {
        row[input] = weight;
    }
    let json = format!(
        r#"{{"inputs_version":1,"seed":0,"layers":[{{"weights":[{row:?}],"bias":[{bias}]}}]}}"#
    );
    Box::leak(Box::new(BidModel::from_json(&json).unwrap()))
}

/// The model's inputs: the hand's 32 cards, the suits taken in order from the trump so that one
/// network serves the four suits; the kind of trump; the level (0 is passing); the seat after the
/// dealer; the current contract, its trump's relation to this one and whether the partner holds
/// it; the calls so far.
pub fn encode(view: &AuctionView, trump: Trump, level: i32) -> Vec<f32> {
    let mut inputs = vec![0.0; INPUTS];
    let first = trump.suit().map_or(0, Suit::ordinal);
    for card in &view.hand {
        let suit = (card.suit.ordinal() + 4 - first) % 4;
        let rank = Rank::ALL.iter().position(|&rank| rank == card.rank);
        if let Some(rank) = rank {
            inputs[suit * 8 + rank] = 1.0;
        }
    }
    let kind = match trump {
        Trump::AllTrumps => 1,
        Trump::NoTrumps => 2,
        _ => 0,
    };
    inputs[32 + kind] = 1.0;
    inputs[35] = level as f32 / MAX_LEVEL;
    inputs[36 + (view.seat + 4 - view.dealer_index) % 4] = 1.0;
    inputs[40] = view.highest_bid as f32 / MAX_LEVEL;
    inputs[41] = f32::from(view.highest_bid_suit == Some(trump));
    inputs[42] = f32::from(view.partner_holds_contract());
    inputs[43] = view.auction.len() as f32 / 8.0;
    inputs[44] = f32::from(view.highest_bid_suit.is_some());
    inputs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bidding::BiddingState;
    use crate::card::{Card, Variant};
    use crate::rng::SplitMix64;

    fn cards(codes: &str) -> Vec<Card> {
        codes
            .split_whitespace()
            .map(|code| code.parse().unwrap())
            .collect()
    }

    fn view(hand: &str) -> AuctionView {
        let bidding = BiddingState::new(Variant::Contree, 0, Box::new(SplitMix64::new(1)));
        let mut view = bidding.auction_view(bidding.active_seat());
        view.hand = cards(hand);
        view
    }

    #[test]
    fn encoding_is_trump_relative() {
        let clubs = encode(&view("JC 9C AD 7H"), Trump::Clubs, 90);
        let diamonds = encode(&view("JD 9D AH 7S"), Trump::Diamonds, 90);
        assert_eq!(clubs, diamonds);
        let hearts = encode(&view("JD 9D AH 7S"), Trump::Hearts, 90);
        assert_ne!(clubs, hearts);
    }

    #[test]
    fn rejects_other_inputs_version() {
        let json = r#"{"inputs_version":99,"seed":0,"layers":[{"weights":[[0.0]],"bias":[0.0]}]}"#;
        assert_eq!(
            BidModel::from_json(json).err(),
            Some(BidModelError::InputsVersion(99))
        );
    }

    #[test]
    fn rejects_a_corrupt_file() {
        assert_eq!(BidModel::from_json("{").err(), Some(BidModelError::Json));
        let ragged = r#"{"inputs_version":1,"seed":0,"layers":[{"weights":[[1.0,2.0],[1.0]],"bias":[0.0,0.0]}]}"#;
        assert_eq!(
            BidModel::from_json(ragged).err(),
            Some(BidModelError::Shape)
        );
    }

    #[test]
    fn predict_matches_a_hand_computed_network() {
        // hidden = relu([1*x0 - 1*x1 + 0.5, -1*x0 + 0]) ; output = 2*h0 + 3*h1 - 1
        let json = r#"{"inputs_version":1,"seed":0,"layers":[
            {"weights":[[1.0,-1.0],[-1.0,0.0]],"bias":[0.5,0.0]},
            {"weights":[[2.0,3.0]],"bias":[-1.0]}]}"#;
        let model = BidModel::from_json(json).unwrap();
        // x = [2, 1]: h0 = 1.5, h1 = relu(-2) = 0 -> 2*1.5 - 1 = 2.0
        assert_eq!(model.predict(&[2.0, 1.0]), 2.0);
    }

    #[test]
    fn embedded_model_loads() {
        assert!(BidModel::embedded().is_some());
    }

    #[test]
    fn embedded_model_is_small() {
        assert!(include_str!("bid_model.json").len() < 100_000);
        assert!(BidModel::embedded().unwrap().layers.len() <= 2);
        assert!(BidModel::embedded().unwrap().layers[0].weights.len() <= 64);
    }

    #[test]
    fn pass_value_encodes_level_zero_in_the_contract_trump() {
        let mut weights = vec![0.0f32; INPUTS];
        weights[35] = 1.0; // the level
        weights[41] = 10.0; // the trump is the contract's
        let json = format!(
            r#"{{"inputs_version":1,"seed":0,"layers":[{{"weights":[{weights:?}],"bias":[0.0]}}]}}"#
        );
        let model = BidModel::from_json(&json).unwrap();
        let mut view = view("JC 9C");
        assert_eq!(model.pass_value(&view), 0.0);
        view.highest_bid = 80;
        view.highest_bid_suit = Some(Trump::Hearts);
        assert_eq!(model.pass_value(&view), 10.0);
        assert!((model.value(&view, Trump::Hearts, 160) - 11.0).abs() < 1e-6);
    }
}
