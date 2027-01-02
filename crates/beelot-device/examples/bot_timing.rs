//! Times the bots' turns of the device's solo matches (US-304, ADR-009): one match per seed at a difficulty, and the
//! time of each accepted action, which includes the bots' turns that follow it. Run it in release:
//! `cargo run --release -p beelot-device --example bot_timing -- challenging 20`.
//! The budget of the Challenging bot is 200 ms (the backlog); a phone is measured separately, on a real device.

use std::time::Duration;

use beelot_device::LocalGame;
use beelot_game::{Difficulty, Variant};
use time::macros::datetime;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let difficulty = match args.get(1).map(String::as_str) {
        Some("relaxed") => Difficulty::Relaxed,
        _ => Difficulty::Challenging,
    };
    let matches: u64 = args.get(2).and_then(|n| n.parse().ok()).unwrap_or(5);
    let now = datetime!(2027-01-02 12:00 UTC);
    let mut times: Vec<Duration> = Vec::new();
    // Per bot turn, an estimate: an action's time split evenly over the bot turns it let play (a human's action with
    // no bot turn counts as its whole time).
    let mut per_bot_turn: Vec<Duration> = Vec::new();
    for seed in 1..=matches {
        let mut game =
            LocalGame::new(seed as i64, difficulty, Variant::Classic, now).expect("a local table");
        for turn in game.play_match(now) {
            times.push(turn.elapsed);
            per_bot_turn.push(turn.elapsed / turn.bot_turns.max(1) as u32);
        }
    }
    let report = |mut values: Vec<Duration>| {
        values.sort();
        let pick = |p: f64| {
            values
                .get(((values.len() as f64 - 1.0) * p) as usize)
                .copied()
                .unwrap_or_default()
        };
        format!(
            "p50={:?} p95={:?} max={:?}",
            pick(0.5),
            pick(0.95),
            values.last().copied().unwrap_or_default()
        )
    };
    println!(
        "difficulty={difficulty:?} matches={matches} actions={}",
        times.len()
    );
    println!("per action:   {}", report(times));
    println!("per bot turn: {} (estimate)", report(per_bot_turn));
}
