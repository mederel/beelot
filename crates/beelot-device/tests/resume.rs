//! A saved local game comes back as it was: the same hand, score and turn, after a save through JSON (US-306).

use beelot_device::{LocalGame, SavedGame};
use beelot_game::{Difficulty, Variant};
use time::macros::datetime;

const NOW: time::OffsetDateTime = datetime!(2027-01-02 12:00 UTC);

fn json(game: &LocalGame) -> String {
    serde_json::to_string(&game.snapshot(NOW)).unwrap()
}

#[test]
fn a_game_saved_midway_resumes_with_the_same_table() {
    let mut game = LocalGame::new(11, Difficulty::Challenging, Variant::Classic, NOW).unwrap();
    // Some of the match, then the app closes: the saved record goes through JSON as the device stores it.
    game.play_for(NOW, 12);
    let stored = serde_json::to_string(&game.save()).unwrap();
    let saved: SavedGame = serde_json::from_str(&stored).unwrap();
    let resumed = LocalGame::resume(&saved).unwrap_or_else(|_| panic!("the saved game resumes"));
    assert_eq!(json(&game), json(&resumed));
    assert_eq!(resumed.save(), saved);
}

#[test]
fn a_game_saved_after_a_match_resumes_the_same_way() {
    let mut game = LocalGame::new(3, Difficulty::Relaxed, Variant::Classic, NOW).unwrap();
    let moves = game.play_match(NOW).len();
    assert!(moves > 0);
    let resumed =
        LocalGame::resume(&game.save()).unwrap_or_else(|_| panic!("the saved game resumes"));
    assert_eq!(json(&game), json(&resumed));
}

#[test]
fn a_saved_game_with_a_refused_action_does_not_resume() {
    let mut game = LocalGame::new(3, Difficulty::Relaxed, Variant::Classic, NOW).unwrap();
    game.play_for(NOW, 3);
    let mut saved = game.save();
    // A card that is not in anyone's hand cannot be played: the rules refuse it.
    saved.actions.push(beelot_device::SavedAction {
        at_ns: NOW.unix_timestamp_nanos(),
        action: serde_json::from_str(r#"{"type":"card","rank":"2","suit":"CLUBS"}"#).unwrap(),
    });
    assert!(LocalGame::resume(&saved).is_err());
}
