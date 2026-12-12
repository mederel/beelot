//! Trains the learned bid evaluation (US-241) on the rows of [`crate::bid_data`]: plain seeded
//! stochastic gradient descent on the squared error, for a linear model (`hidden = 0`) or a network
//! with one hidden layer of ReLU units. The labels are scaled to hundreds of points while training
//! and the scale is folded back into the output layer, so the model's output is in points. The
//! result is the JSON the game crate embeds (`bot/bid_model.json`).

use beelot_game::bot::bid_model::{BidModel, INPUTS, INPUTS_VERSION, encode};
use beelot_game::{RandomSource, SplitMix64, Trump, shuffle};
use serde_json::json;

use crate::bid_data::BidRow;

const SCALE: f32 = 100.0;

#[derive(Clone, Debug)]
pub struct TrainOptions {
    /// Hidden units; 0 trains the linear model.
    pub hidden: usize,
    pub epochs: u32,
    pub seed: i64,
    /// The starting learning rate, which falls linearly to a tenth over the epochs.
    pub rate: f32,
    /// How many (trump, level) bids, besides passing, each row teaches in each epoch.
    pub bids_per_row: usize,
}

/// Mean squared errors, in squared score points.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub train_mse: f64,
    pub validation_mse: f64,
    /// The validation error of predicting the training mean of each trump (and of passing).
    pub baseline_mse: f64,
}

/// One layer of weights, a row per output.
struct Layer {
    weights: Vec<Vec<f32>>,
    bias: Vec<f32>,
}

/// The model while training: `hidden` ReLU units and a linear output, or just the output.
struct Net {
    hidden: Option<Layer>,
    output: Layer,
}

impl Net {
    fn new(hidden: usize, random: &mut SplitMix64) -> Net {
        let mut layer = |outputs: usize, inputs: usize| {
            let limit = 1.0 / (inputs as f32).sqrt();
            Layer {
                weights: (0..outputs)
                    .map(|_| (0..inputs).map(|_| uniform(random) * limit).collect())
                    .collect(),
                bias: vec![0.0; outputs],
            }
        };
        if hidden == 0 {
            Net {
                hidden: None,
                output: Layer {
                    weights: vec![vec![0.0; INPUTS]],
                    bias: vec![0.0],
                },
            }
        } else {
            let first = layer(hidden, INPUTS);
            Net {
                hidden: Some(first),
                output: layer(1, hidden),
            }
        }
    }

    fn hidden_activations(&self, x: &[f32]) -> Vec<f32> {
        match &self.hidden {
            Some(layer) => layer
                .weights
                .iter()
                .zip(&layer.bias)
                .map(|(row, bias)| (bias + dot(row, x)).max(0.0))
                .collect(),
            None => x.to_vec(),
        }
    }

    /// One gradient step on `(x, target)`, the squared error halved.
    fn step(&mut self, x: &[f32], target: f32, rate: f32) {
        let activations = self.hidden_activations(x);
        let error = self.output.bias[0] + dot(&self.output.weights[0], &activations) - target;
        if let Some(layer) = &mut self.hidden {
            for (unit, row) in layer.weights.iter_mut().enumerate() {
                if activations[unit] > 0.0 {
                    let gradient = error * self.output.weights[0][unit];
                    for (weight, input) in row.iter_mut().zip(x) {
                        *weight -= rate * gradient * input;
                    }
                    layer.bias[unit] -= rate * gradient;
                }
            }
        }
        for (weight, activation) in self.output.weights[0].iter_mut().zip(&activations) {
            *weight -= rate * error * activation;
        }
        self.output.bias[0] -= rate * error;
    }

    /// The model's JSON, the output layer scaled back to points.
    fn to_json(&self, seed: i64) -> String {
        let scaled = Layer {
            weights: vec![self.output.weights[0].iter().map(|w| w * SCALE).collect()],
            bias: vec![self.output.bias[0] * SCALE],
        };
        let layer = |layer: &Layer| json!({ "weights": layer.weights, "bias": layer.bias });
        let layers: Vec<_> = self
            .hidden
            .iter()
            .map(layer)
            .chain([layer(&scaled)])
            .collect();
        json!({ "inputs_version": INPUTS_VERSION, "seed": seed, "layers": layers }).to_string()
    }
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// A number in [-1, 1].
fn uniform(random: &mut SplitMix64) -> f32 {
    random.next_int(2_000_001) as f32 / 1_000_000.0 - 1.0
}

/// The inputs and label of a row's `index`th trump at its `level_index`th level; passing for `None`.
fn sample(row: &BidRow, pick: Option<(usize, usize)>) -> (Vec<f32>, f32) {
    match pick {
        Some((trump, level)) => {
            let bid = &row.bids[trump];
            let level_value = bid.first_level + 10 * level as i32;
            (
                encode(&row.view, bid.trump, level_value),
                bid.scores[level] as f32,
            )
        }
        None => (
            encode(
                &row.view,
                row.view.highest_bid_suit.unwrap_or(Trump::Clubs),
                0,
            ),
            row.pass as f32,
        ),
    }
}

/// Trains on `train`, reports on `validation`, and returns the model as JSON.
pub fn train(
    train: &[BidRow],
    validation: &[BidRow],
    options: &TrainOptions,
) -> Result<(String, Report), &'static str> {
    if train.is_empty() || validation.is_empty() {
        return Err("Training needs rows to train and to validate on.");
    }
    let mut random = SplitMix64::new(options.seed);
    let mut net = Net::new(options.hidden, &mut random);
    let mut order: Vec<usize> = (0..train.len()).collect();
    for epoch in 0..options.epochs {
        let progress = epoch as f32 / options.epochs.max(1) as f32;
        let rate = options.rate * (1.0 - 0.9 * progress);
        shuffle(&mut order, &mut random);
        for &index in &order {
            let row = &train[index];
            let mut picks = vec![None];
            for _ in 0..options.bids_per_row {
                let trump = random.next_int(row.bids.len() as i32) as usize;
                let levels = row.bids[trump].scores.len() as i32;
                picks.push(Some((trump, random.next_int(levels) as usize)));
            }
            for pick in picks {
                let (inputs, label) = sample(row, pick);
                net.step(&inputs, label / SCALE, rate);
            }
        }
    }
    let json = net.to_json(options.seed);
    let model = BidModel::from_json(&json).map_err(|_| "The trained model is not valid.")?;
    let means = Means::of(train);
    let report = Report {
        train_mse: mse(
            train.iter().take(5_000),
            |row, trump, level| model.value(&row.view, trump, level),
            |row| model.pass_value(&row.view),
        ),
        validation_mse: mse(
            validation.iter(),
            |row, trump, level| model.value(&row.view, trump, level),
            |row| model.pass_value(&row.view),
        ),
        baseline_mse: mse(
            validation.iter(),
            |_, trump, _| means.bid(trump),
            |_| means.pass,
        ),
    };
    Ok((json, report))
}

/// The mean label of each trump and of passing.
struct Means {
    bids: Vec<(Trump, f64)>,
    pass: f64,
}

impl Means {
    fn of(rows: &[BidRow]) -> Means {
        let mut sums = vec![(0.0, 0usize); Trump::ALL.len()];
        let mut pass = 0.0;
        for row in rows {
            pass += f64::from(row.pass);
            for bid in &row.bids {
                let index = Trump::ALL.iter().position(|&t| t == bid.trump).unwrap_or(0);
                sums[index].0 += bid.scores.iter().map(|&s| f64::from(s)).sum::<f64>();
                sums[index].1 += bid.scores.len();
            }
        }
        Means {
            bids: Trump::ALL
                .iter()
                .zip(&sums)
                .map(|(&trump, &(sum, count))| (trump, sum / count.max(1) as f64))
                .collect(),
            pass: pass / rows.len() as f64,
        }
    }

    fn bid(&self, trump: Trump) -> f64 {
        self.bids
            .iter()
            .find(|(t, _)| *t == trump)
            .map_or(0.0, |(_, mean)| *mean)
    }
}

/// The mean squared error over every (trump, level) label and every pass label of the rows.
fn mse<'a>(
    rows: impl Iterator<Item = &'a BidRow>,
    bid: impl Fn(&BidRow, Trump, i32) -> f64,
    pass: impl Fn(&BidRow) -> f64,
) -> f64 {
    let (mut sum, mut count) = (0.0, 0usize);
    for row in rows {
        for entry in &row.bids {
            for (index, &score) in entry.scores.iter().enumerate() {
                let level = entry.first_level + 10 * index as i32;
                sum += (bid(row, entry.trump, level) - f64::from(score)).powi(2);
                count += 1;
            }
        }
        sum += (pass(row) - f64::from(row.pass)).powi(2);
        count += 1;
    }
    sum / count.max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bid_data::rows_for_deal;
    use beelot_game::Rank;
    use beelot_game::bot::arena::arena_bot;

    /// Real views whose labels are a known function of the hand: ten points a card of the trump
    /// suit, five an ace under all trumps and no trumps, nothing for passing.
    fn synthetic(first: i64, deals: i64) -> Vec<BidRow> {
        let bots = vec![arena_bot("current").unwrap()];
        let mut rows = Vec::new();
        for deal in first..first + deals {
            for mut row in rows_for_deal(deal, (deal % 4) as usize, &bots, 0) {
                let hand = row.view.hand.clone();
                for bid in &mut row.bids {
                    let value = match bid.trump.suit() {
                        Some(suit) => 10 * hand.iter().filter(|card| card.suit == suit).count(),
                        None => 5 * hand.iter().filter(|card| card.rank == Rank::Ace).count(),
                    } as i32;
                    bid.scores.iter_mut().for_each(|score| *score = value);
                }
                row.pass = 0;
                rows.push(row);
            }
        }
        rows
    }

    fn options(hidden: usize) -> TrainOptions {
        TrainOptions {
            hidden,
            epochs: 12,
            seed: 3,
            rate: 0.02,
            bids_per_row: 6,
        }
    }

    #[test]
    fn training_is_deterministic_for_a_seed() {
        let rows = synthetic(0, 60);
        let first = train(&rows, &rows, &options(8)).unwrap();
        assert_eq!(first, train(&rows, &rows, &options(8)).unwrap());
    }

    #[test]
    fn network_fits_a_synthetic_target_better_than_the_mean() {
        let training = synthetic(0, 300);
        let validation = synthetic(1000, 60);
        let (_, report) = train(&training, &validation, &options(16)).unwrap();
        assert!(
            report.validation_mse < report.baseline_mse / 2.0,
            "{report:?}"
        );
    }

    #[test]
    fn output_loads_in_the_game_crate() {
        let rows = synthetic(0, 20);
        let (json, _) = train(&rows, &rows, &options(4)).unwrap();
        assert!(BidModel::from_json(&json).is_ok());
    }

    #[test]
    fn hidden_zero_gives_a_linear_model() {
        let rows = synthetic(0, 20);
        let (json, _) = train(&rows, &rows, &options(0)).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["layers"].as_array().unwrap().len(), 1);
        assert_eq!(
            value["layers"][0]["weights"][0].as_array().unwrap().len(),
            INPUTS
        );
    }
}
