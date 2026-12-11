//! Replays the debug file a player downloaded from a table (US-262): rebuilds the game from its events and prints it.

use std::path::PathBuf;
use std::process::ExitCode;

use beelot_arena::replay;
use clap::Parser;

/// Replays the debug file of a game and prints its deals, bids, tricks and score.
#[derive(Parser)]
#[command(version, about)]
struct Options {
    /// The file downloaded with "Download game file".
    file: PathBuf,
    /// Stops at this version of the table.
    #[arg(long)]
    until: Option<u64>,
    /// Fails when the replay does not give the deals and the score the file's summary gives.
    #[arg(long)]
    check: bool,
}

fn main() -> ExitCode {
    let options = Options::parse();
    let result = std::fs::read_to_string(&options.file)
        .map_err(|error| format!("cannot read {}: {error}", options.file.display()))
        .and_then(|text| replay::read(&text))
        .and_then(|file| replay::report(&file, options.until, options.check));
    match result {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
