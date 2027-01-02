//! A local table plays with no server: same seed, same JSON; a full seeded match plays out through `act` alone.

use beelot_device::LocalGame;
use beelot_game::{Difficulty, Trump, Variant};
use beelot_table::Action;
use time::macros::datetime;

const NOW: time::OffsetDateTime = datetime!(2027-01-02 12:00 UTC);

fn play_one_match(game: &mut LocalGame) -> usize {
    let mut actions = 0;
    let mut stuck = 0;
    while actions < 2000 && stuck <= 20 {
        let mut candidates: Vec<Action> = Vec::new();
        if let Some(board) = game.table().board() {
            for card in board.legal_cards(0) {
                let rank = card.rank.label().to_string();
                candidates.push(Action::Card {
                    rank,
                    suit: card.suit,
                    declare: None,
                });
            }
        }
        if game.table().bidding().is_some() {
            candidates.push(Action::Pass);
            candidates.push(Action::Contract {
                value: 80,
                suit: Some(Trump::Hearts),
            });
        }
        candidates.extend([
            Action::ContinueTrick,
            Action::NextRound,
            Action::Ready { ready: true },
            Action::Start {
                fill_with_bots: true,
            },
        ]);
        let mut moved = false;
        for action in candidates {
            let before = game.table().entries().len();
            if game.act(action, NOW).is_ok() && game.table().entries().len() > before {
                moved = true;
                actions += 1;
                break;
            }
        }
        stuck = if moved { 0 } else { stuck + 1 };
        if game
            .table()
            .match_score()
            .is_some_and(|score| score.complete())
        {
            break;
        }
    }
    actions
}

#[test]
fn the_same_seed_and_actions_give_the_same_snapshot_json() {
    let mut first = LocalGame::new(5, Difficulty::Relaxed, Variant::Classic, NOW).unwrap();
    let mut second = LocalGame::new(5, Difficulty::Relaxed, Variant::Classic, NOW).unwrap();
    assert_eq!(
        serde_json::to_string(&first.snapshot(NOW)).unwrap(),
        serde_json::to_string(&second.snapshot(NOW)).unwrap()
    );
    let moves = play_one_match(&mut first);
    let same = play_one_match(&mut second);
    assert_eq!(moves, same);
    assert_eq!(
        serde_json::to_string(&first.snapshot(NOW)).unwrap(),
        serde_json::to_string(&second.snapshot(NOW)).unwrap()
    );
}

#[test]
fn a_seeded_solo_match_finishes_through_act_alone() {
    let mut game = LocalGame::new(5, Difficulty::Relaxed, Variant::Classic, NOW).unwrap();
    let actions = play_one_match(&mut game);
    assert!(actions > 0, "the game accepted no action");
    assert!(
        game.table()
            .match_score()
            .is_some_and(|score| score.complete()),
        "the match did not end within the budget ({actions} actions)"
    );
}
