//! The tutorial table (US-199): lessons played through, a coach that accepts only its card, a free game that is never
//! handed to the history.

use beelot_game::bot::hints::{CardReason, WhyNot};
use beelot_game::bot::strategies;
use beelot_game::{Card, Difficulty};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

use crate::tutorial::{Tutorial, lesson, lessons};
use crate::{Action, Actor, Refusal, Table, TableSetup};

const T0: OffsetDateTime = datetime!(2026-11-23 12:00 UTC);

fn card(code: &str) -> Card {
    code.parse().unwrap()
}

fn lesson_table(id: &str) -> Table {
    Table::tutorial(
        Uuid::new_v4(),
        Tutorial::Lesson { id: id.into() },
        TableSetup::seeded(1),
        T0,
    )
    .unwrap()
}

fn play(table: &mut Table, card: Card) -> Result<crate::Outcome, Refusal> {
    table.apply(
        Actor::Device,
        Action::Card {
            rank: card.rank.label().into(),
            suit: card.suit,
            declare: None,
        },
        T0,
    )
}

fn code(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Conflict { code, .. } => code,
        other => panic!("not a conflict: {other:?}"),
    }
}

#[test]
fn a_lesson_table_starts_in_the_play_with_the_lessons_hands() {
    for lesson in lessons() {
        let table = lesson_table(lesson.id);
        let board = table.board().expect("a lesson starts in the play");
        let hands = lesson.hands();
        for (seat, expected) in hands.iter().enumerate() {
            let mut held = board.hand(seat).to_vec();
            let mut expected = expected.clone();
            let by_code = |card: &Card| card.to_string();
            held.sort_by_key(by_code);
            expected.sort_by_key(by_code);
            // Bots that play before the player have already played the script's first cards.
            assert!(
                held.iter().all(|card| expected.contains(card)),
                "{}",
                lesson.id
            );
        }
        assert_eq!(
            table.tutorial_kind().cloned(),
            Some(Tutorial::Lesson {
                id: lesson.id.into()
            })
        );
    }
}

#[test]
fn the_coach_names_the_scripted_card_on_the_players_turn() {
    let table = lesson_table("trump-and-jack");
    let coach = table.coach().expect("the player's turn");
    assert_eq!(coach.card, card("JC"));
    assert_eq!(coach.why, CardReason::LeadTrumps);
    assert_eq!(coach.others.len(), 7);
    assert!(
        coach
            .others
            .contains(&(card("AC"), WhyNot::StrongerTrumpFirst))
    );
    let progress = coach.lesson.expect("a lesson");
    assert_eq!((progress.number, progress.lessons), (2, 6));
    assert_eq!((progress.step, progress.steps), (0, 2));
}

#[test]
fn a_legal_card_that_is_not_coached_is_refused_and_changes_nothing() {
    let mut table = lesson_table("trump-and-jack");
    let version = table.version();
    let hand = table.board().unwrap().hand(0).to_vec();
    let refusal = play(&mut table, card("AC")).unwrap_err();
    assert_eq!(code(refusal), "tutorial-card");
    assert_eq!(table.version(), version);
    assert_eq!(table.board().unwrap().hand(0), hand.as_slice());
}

#[test]
fn an_illegal_card_keeps_its_usual_refusal() {
    // The player holds a single heart, the suit led: any other card is illegal.
    let mut table = lesson_table("follow-suit");
    let refusal = play(&mut table, card("AD")).unwrap_err();
    assert_eq!(code(refusal), "illegal-card");
}

#[test]
fn there_is_no_coach_outside_the_players_turn() {
    let mut table = lesson_table("trump-and-jack");
    play(&mut table, card("JC")).unwrap();
    assert!(table.coach().is_none(), "the trick is being reviewed");
}

#[test]
fn playing_the_coached_cards_finishes_every_lesson() {
    for lesson in lessons() {
        let mut table = lesson_table(lesson.id);
        assert!(!table.lesson_done(), "{}", lesson.id);
        let mut steps = 0;
        while !table.lesson_done() {
            if table.board().unwrap().reviewing_completed_trick() {
                table
                    .apply(Actor::Device, Action::ContinueTrick, T0)
                    .unwrap();
                continue;
            }
            let coach = table
                .coach()
                .unwrap_or_else(|| panic!("{}: no coach at step {steps}", lesson.id));
            play(&mut table, coach.card).unwrap();
            steps += 1;
            assert!(steps <= 8, "{} does not end", lesson.id);
        }
        assert_eq!(steps, lesson.coached.len(), "{}", lesson.id);
    }
}

#[test]
fn a_lesson_that_is_not_listed_is_not_found() {
    let made = Table::tutorial(
        Uuid::new_v4(),
        Tutorial::Lesson { id: "nope".into() },
        TableSetup::seeded(1),
        T0,
    );
    assert!(matches!(made, Err(Refusal::NotFound)));
    assert!(lesson("nope").is_none());
}

#[test]
fn the_free_game_is_coached_to_the_end_and_never_handed_to_the_history() {
    let mut table =
        Table::tutorial(Uuid::new_v4(), Tutorial::Free, TableSetup::seeded(7), T0).unwrap();
    for turn in 0..5_000 {
        if table.match_score().is_some_and(|score| score.complete()) {
            return;
        }
        let outcome = if let Some(bidding) = table.bidding().filter(|_| table.board().is_none()) {
            assert!(table.coach().is_none(), "no card to coach in the auction");
            let suit = bidding.upturned_card().expect("a classic deal").suit;
            table.apply(Actor::Device, Action::Trump { suit }, T0)
        } else if table.board().unwrap().round_result().is_some() {
            table.apply(Actor::Device, Action::NextRound, T0)
        } else if table.board().unwrap().reviewing_completed_trick() {
            table.apply(Actor::Device, Action::ContinueTrick, T0)
        } else {
            let coach = table.coach().expect("the player's turn to play");
            let legal = table.board().unwrap().legal_cards(0);
            assert!(legal.contains(&coach.card), "turn {turn}");
            assert_eq!(coach.others.len(), legal.len() - 1);
            play(&mut table, coach.card)
        }
        .unwrap_or_else(|refusal| panic!("turn {turn}: {refusal}"));
        assert!(
            outcome.finished.is_none(),
            "a tutorial match is not recorded"
        );
    }
    panic!("the match does not end");
}

#[test]
fn an_origin_saved_before_tutorials_reads_as_none() {
    let table = lesson_table("what-is-a-trick");
    let mut saved = serde_json::to_value(table.origin()).unwrap();
    assert_eq!(saved["tutorial"]["type"], "lesson");
    saved.as_object_mut().unwrap().remove("tutorial");
    let origin: crate::Origin = serde_json::from_value(saved).unwrap();
    assert_eq!(origin.tutorial, None);
}

/// Plays a lesson's script, then the rest of the round with `difficulty`'s bot in every seat (the player included, as
/// a learner who keeps following good play would), and returns the awarded points of the player's team and of the
/// opponents, and whether the player's team made its contract.
fn play_out(lesson: &crate::tutorial::Lesson, difficulty: Difficulty) -> (i32, i32, bool) {
    let mut board = lesson.bidding().into_board().expect("a preset board");
    let script = lesson.script();
    let rest = strategies::for_difficulty(difficulty);
    for turn in 0..32 {
        if board.reviewing_completed_trick() {
            board.continue_after_trick().unwrap();
        }
        // The last trick is played by itself once the seventh is continued.
        if board.round_result().is_some() {
            break;
        }
        let seat = board.active_seat();
        let view = board.play_view(seat);
        let card = match script.get(turn) {
            Some(&card) => card,
            None => rest.choose_card(&view),
        };
        board.play(seat, card, false).unwrap();
    }
    let result = board.round_result().expect("the round is over");
    (
        result.north_south_awarded,
        result.east_west_awarded,
        result.contract_made,
    )
}

#[test]
fn every_lesson_is_won_by_the_players_team_however_the_rest_is_played() {
    for lesson in lessons() {
        // The Challenging bot draws its plays at random: several rounds, none of which may be lost.
        let rounds = [Difficulty::Relaxed]
            .into_iter()
            .chain([Difficulty::Challenging; 5]);
        for difficulty in rounds {
            let (ours, theirs, made) = play_out(lesson, difficulty);
            assert!(made, "{} ({difficulty:?}): the contract falls", lesson.id);
            assert!(
                ours > theirs,
                "{} ({difficulty:?}): {ours} to {theirs}",
                lesson.id
            );
        }
    }
}

#[test]
fn the_player_always_holds_a_trump_they_can_defend() {
    // "follow-suit" teaches following the suit led, not defending trump: its player holds no
    // jack or nine of trump, and the lesson is still won (see the test above).
    const NOT_ABOUT_TRUMP: [&str; 1] = ["follow-suit"];
    for lesson in lessons() {
        if NOT_ABOUT_TRUMP.contains(&lesson.id) {
            continue;
        }
        let [player, ..] = lesson.hands();
        let jack_or_nine = player
            .iter()
            .any(|card| card.suit == lesson.trump && matches!(card.rank.label(), "J" | "9"));
        assert!(jack_or_nine, "{}: no top trump for the player", lesson.id);
    }
}
