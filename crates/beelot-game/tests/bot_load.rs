//! Searching bots under load (US-242): with more searches than cores, each takes fewer samples and still answers within
//! its time budget.

use std::sync::{Barrier, Mutex};
use std::thread;
use std::time::Duration;

use beelot_game::bidding::BiddingState;
use beelot_game::board::{GameBoard, PlayView};
use beelot_game::bot::BotStrategy;
use beelot_game::bot::load::{self, Decision, DecisionKind};
use beelot_game::bot::rule_based::RuleBasedStrategy;
use beelot_game::bot::sampling::SamplingStrategy;
use beelot_game::bot::turns::{play_turn, take_auction_turn};
use beelot_game::card::Variant;
use beelot_game::rng::SplitMix64;

static DECISIONS: Mutex<Vec<Decision>> = Mutex::new(Vec::new());

fn record(decision: &Decision) {
    DECISIONS.lock().unwrap().push(*decision);
}

/// A Contrée round played by the rules up to its fourth trick: a bot searches from there.
fn view_at_fourth_trick() -> PlayView {
    let rules = RuleBasedStrategy::new();
    for seed in 1.. {
        let mut bidding = BiddingState::new(Variant::Contree, 0, Box::new(SplitMix64::new(seed)));
        while bidding.completed_board().is_none() && bidding.deals() == 1 {
            take_auction_turn(&mut bidding, &rules).unwrap();
        }
        let Some(mut board) = bidding.into_board() else {
            continue;
        };
        while board.play_view(board.active_seat()).tricks.len() < 4
            || board.reviewing_completed_trick()
        {
            step(&mut board, &rules);
        }
        return board.play_view(board.active_seat());
    }
    unreachable!()
}

fn step(board: &mut GameBoard, rules: &RuleBasedStrategy) {
    if board.reviewing_completed_trick() {
        board.continue_after_trick().unwrap();
    } else {
        play_turn(board, rules).unwrap();
    }
}

#[test]
fn bots_searching_beyond_the_cores_take_fewer_samples_and_stay_in_time() {
    load::set_observer(record);
    // One core and eight bots at once: the machine running the test is not the load.
    load::set_cores(1);
    let budget = Duration::from_millis(200);
    let view = view_at_fourth_trick();
    let bots = 8;
    let barrier = Barrier::new(bots);
    thread::scope(|scope| {
        for seed in 0..bots as i64 {
            let (view, barrier) = (&view, &barrier);
            scope.spawn(move || {
                let strategy = SamplingStrategy::with_settings(seed, 50, Some(budget), 3);
                barrier.wait();
                strategy.choose_card(view);
            });
        }
    });

    let decisions = DECISIONS.lock().unwrap();
    assert_eq!(decisions.len(), bots, "every search was observed");
    assert!(
        decisions.iter().any(|decision| decision.searching > 1),
        "the searches overlapped"
    );
    for decision in decisions.iter() {
        assert_eq!(decision.kind, DecisionKind::Card);
        let cap = load::scaled(decision.full_samples, 10, decision.searching, 1);
        assert!(
            decision.samples <= cap,
            "{} samples with {} searching, at most {cap}",
            decision.samples,
            decision.searching
        );
        // The budget, and a generous slack for a loaded runner.
        assert!(
            decision.elapsed < budget + Duration::from_millis(300),
            "a decision took {:?}",
            decision.elapsed
        );
    }
    assert!(
        decisions
            .iter()
            .any(|decision| decision.samples < decision.full_samples),
        "some search took fewer than its full samples"
    );
}
