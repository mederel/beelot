//! A local table plays with no server: same seed, same JSON; a full seeded match plays out through `act` alone.

use beelot_device::LocalGame;
use beelot_game::{Difficulty, Variant};
use time::macros::datetime;

const NOW: time::OffsetDateTime = datetime!(2027-01-02 12:00 UTC);

#[test]
fn the_same_seed_and_actions_give_the_same_snapshot_json() {
    let mut first = LocalGame::new(5, Difficulty::Relaxed, Variant::Classic, NOW).unwrap();
    let mut second = LocalGame::new(5, Difficulty::Relaxed, Variant::Classic, NOW).unwrap();
    assert_eq!(
        serde_json::to_string(&first.snapshot(NOW)).unwrap(),
        serde_json::to_string(&second.snapshot(NOW)).unwrap()
    );
    let moves = first.play_match(NOW).len();
    let same = second.play_match(NOW).len();
    assert_eq!(moves, same);
    assert_eq!(
        serde_json::to_string(&first.snapshot(NOW)).unwrap(),
        serde_json::to_string(&second.snapshot(NOW)).unwrap()
    );
}

#[test]
fn a_seeded_solo_match_finishes_through_act_alone() {
    let mut game = LocalGame::new(5, Difficulty::Relaxed, Variant::Classic, NOW).unwrap();
    let actions = game.play_match(NOW).len();
    assert!(actions > 0, "the game accepted no action");
    assert!(
        game.table()
            .match_score()
            .is_some_and(|score| score.complete()),
        "the match did not end within the budget ({actions} actions)"
    );
}

#[test]
fn challenging_games_with_the_same_seed_replay_the_same() {
    let mut first = LocalGame::new(7, Difficulty::Challenging, Variant::Classic, NOW).unwrap();
    let mut second = LocalGame::new(7, Difficulty::Challenging, Variant::Classic, NOW).unwrap();
    let a = first.play_match(NOW).len();
    let b = second.play_match(NOW).len();
    assert_eq!(a, b);
    assert_eq!(
        serde_json::to_string(&first.snapshot(NOW)).unwrap(),
        serde_json::to_string(&second.snapshot(NOW)).unwrap()
    );
}
