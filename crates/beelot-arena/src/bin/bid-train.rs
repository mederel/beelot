//! Trains the learned bid evaluation (US-241) on the files `bid-export` wrote, and writes the model
//! the game crate embeds (`crates/beelot-game/src/bot/bid_model.json`).

use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use beelot_arena::bid_data::BidRow;
use beelot_arena::bid_train::{TrainOptions, train};
use clap::Parser;

/// Fits a bid model, with hidden units or, with `--hidden 0`, a linear one.
#[derive(Parser)]
#[command(version, about)]
struct Options {
    /// The training lines.
    #[arg(long, default_value = "target/bid-data/train.jsonl")]
    data: PathBuf,
    /// The validation lines, from other seeds than the training's.
    #[arg(long, default_value = "target/bid-data/validation.jsonl")]
    validation: PathBuf,
    /// The hidden units; 0 trains the linear model.
    #[arg(long, default_value_t = 64)]
    hidden: usize,
    #[arg(long, default_value_t = 12)]
    epochs: u32,
    #[arg(long, default_value_t = 1, allow_negative_numbers = true)]
    seed: i64,
    /// The starting learning rate.
    #[arg(long, default_value_t = 0.01)]
    rate: f32,
    /// The (trump, level) bids each row teaches in each epoch, besides passing.
    #[arg(long, default_value_t = 8)]
    bids_per_row: usize,
    /// Where to write the model.
    #[arg(long, default_value = "target/bid-data/bid_model.json")]
    out: PathBuf,
}

fn read(path: &Path) -> std::io::Result<Vec<BidRow>> {
    BufReader::new(File::open(path)?)
        .lines()
        .map(|line| serde_json::from_str(&line?).map_err(std::io::Error::other))
        .collect()
}

fn main() -> ExitCode {
    let options = Options::parse();
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let (training, validation) = (read(&options.data)?, read(&options.validation)?);
        let (json, report) = train(
            &training,
            &validation,
            &TrainOptions {
                hidden: options.hidden,
                epochs: options.epochs,
                seed: options.seed,
                rate: options.rate,
                bids_per_row: options.bids_per_row,
            },
        )?;
        if let Some(folder) = options.out.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&options.out, &json)?;
        println!(
            "{} training rows, {} validation rows, model {} bytes\ntrain MSE {:.1}\nvalidation MSE {:.1}\nbaseline MSE {:.1} (the mean of each trump)",
            training.len(),
            validation.len(),
            json.len(),
            report.train_mse,
            report.validation_mse,
            report.baseline_mse
        );
        Ok(())
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
