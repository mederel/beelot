//! Exports seeded Contrée self-play auctions as the training data of the learned bid evaluation
//! (US-241). The line format is documented in `pages/docs/arena.html`.

use std::fs::{self, File};
use std::io::BufWriter;
use std::path::PathBuf;
use std::process::ExitCode;

use beelot_arena::bid_data::export;
use clap::Parser;

/// Plays seeded auctions and writes one JSON line per bidding turn.
#[derive(Parser)]
#[command(version, about)]
struct Options {
    /// The seed the deals are dealt from.
    #[arg(long, default_value_t = 1, allow_negative_numbers = true)]
    seed_from: i64,
    /// The number of deals.
    #[arg(long, default_value_t = 200_000, value_parser = clap::value_parser!(u32).range(1..))]
    deals: u32,
    /// The arena bots that bid, in rotation around the table.
    #[arg(
        long,
        value_delimiter = ',',
        default_value = "current,cautious,aggressive,relaxed-mistakes"
    )]
    bots: Vec<String>,
    /// Where to write the lines.
    #[arg(long, default_value = "target/bid-data/train.jsonl")]
    out: PathBuf,
}

fn main() -> ExitCode {
    let options = Options::parse();
    let result = (|| -> std::io::Result<u64> {
        if let Some(folder) = options.out.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut out = BufWriter::new(File::create(&options.out)?);
        let names: Vec<&str> = options.bots.iter().map(String::as_str).collect();
        export(options.seed_from, options.deals, &names, &mut out)
    })();
    match result {
        Ok(rows) => {
            println!("{rows} rows written to {}", options.out.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
