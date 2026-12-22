//! A Coiffeur table (US-221): a solo match of twenty deals with the bots, the choice of a cell as a table action and
//! its refusals, undo in a Slalom, the slate in the snapshot after a reload, the rematch and the lobby's target.

use beelot_game::bot::strategies;
use beelot_game::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurPlay, Order};
use beelot_game::{Card, Difficulty, Suit, Team, Trump, Variant};
use beelot_server::api::{Viewer, snapshot};
use beelot_server::tables::finished::FinishedMatch;
use beelot_server::tables::{Action, Actor, Lobby, Refusal, Table, TableSetup, local_seats};
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-11-29 12:00 UTC);

fn table(seed: i64, seats: Option<&[Option<String>]>) -> Table {
    Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(seats).unwrap(),
            Variant::Coiffeur,
            false,
            false,
            0,
        ),
        TableSetup::seeded(seed).with_strategy(strategies::for_difficulty(Difficulty::Relaxed)),
        T0,
    )
}

fn solo(seed: i64) -> Table {
    table(seed, None)
}

fn pass_and_play(seed: i64) -> Table {
    let names: Vec<Option<String>> = ["Ana", "Ben", "Cleo", "Dan"]
        .into_iter()
        .map(|name| Some(name.to_owned()))
        .collect();
    table(seed, Some(&names))
}

fn card_action(card: Card) -> Action {
    Action::Card {
        rank: card.rank.label().into(),
        suit: card.suit,
        declare: None,
    }
}

fn view(table: &Table, viewer: Viewer) -> Value {
    serde_json::to_value(snapshot(table, viewer, T0)).unwrap()
}

/// The play a cell holds when nothing else is asked: the cell's suit, its order, a joker's hearts.
fn play_of(cell: CoiffeurCell) -> CoiffeurPlay {
    match cell {
        CoiffeurCell::Spades => CoiffeurPlay::Suit { suit: Suit::Spades },
        CoiffeurCell::Clubs => CoiffeurPlay::Suit { suit: Suit::Clubs },
        CoiffeurCell::Diamonds => CoiffeurPlay::Suit {
            suit: Suit::Diamonds,
        },
        CoiffeurCell::Hearts | CoiffeurCell::Joker1 | CoiffeurCell::Joker2 => {
            CoiffeurPlay::Suit { suit: Suit::Hearts }
        }
        CoiffeurCell::Obenabe => CoiffeurPlay::Obenabe,
        CoiffeurCell::Undenufe => CoiffeurPlay::Undenufe,
        CoiffeurCell::Slalom => CoiffeurPlay::Slalom {
            first: Order::TopDown,
        },
        CoiffeurCell::Gustav => CoiffeurPlay::Gustav {
            first: Order::BottomUp,
        },
    }
}

fn choose(cell: CoiffeurCell) -> Action {
    Action::ChooseCoiffeur {
        choice: CoiffeurChoice {
            cell,
            play: play_of(cell),
        },
    }
}

/// The device's next move: the next card or round, or the first open cell of the chooser's team.
fn next_move(table: &Table) -> Action {
    if let Some(board) = table.board() {
        if board.round_result().is_some() {
            Action::NextRound
        } else if board.reviewing_completed_trick() {
            Action::ContinueTrick
        } else {
            card_action(board.legal_cards(board.active_seat())[0])
        }
    } else {
        let bidding = table.bidding().expect("a choice");
        let seat = bidding.active_seat();
        choose(bidding.auction_view(seat).coiffeur_open[0])
    }
}

fn play_until(table: &mut Table, done: impl Fn(&Table) -> bool) -> Option<FinishedMatch> {
    let mut finished = None;
    for _ in 0..5_000 {
        if done(table) {
            return finished;
        }
        let action = next_move(table);
        let outcome = table
            .apply(Actor::Device, action.clone(), T0)
            .unwrap_or_else(|error| panic!("{action:?}: {error:?}"));
        finished = outcome.finished.or(finished);
    }
    panic!("the table never reached the point");
}

/// The cards of every round (US-276): as many records as rounds, one card from each seat in every trick.
fn assert_cards(finished: &FinishedMatch, seats: usize) {
    assert_eq!(finished.hands.len(), finished.rounds.len());
    for hand in &finished.hands {
        assert!(!hand.tricks.is_empty());
        assert!(hand.tricks.iter().all(|trick| trick.cards.len() == seats));
    }
}

fn complete(table: &Table) -> bool {
    table.match_score().is_some_and(|score| score.complete())
}

#[test]
fn a_solo_coiffeur_match_is_twenty_deals_and_a_rematch_starts_an_empty_slate() {
    let mut table = solo(5);
    assert_eq!(table.match_score().unwrap().target(), 0);
    let finished = play_until(&mut table, complete).unwrap();
    assert_cards(&finished, 4);
    // A Slalom or a Gustav changes mode during the round: each trick's is kept (US-276).
    assert!(
        finished
            .hands
            .iter()
            .all(|hand| hand.modes.len() == hand.tricks.len())
    );
    let score = table.match_score().unwrap();
    assert_eq!(score.rounds().len(), 20);
    let slate = score.coiffeur_slate().unwrap();
    assert!(slate.is_full(Team::NorthSouth) && slate.is_full(Team::EastWest));
    assert!(score.winner().is_some());
    table.apply(Actor::Device, Action::Rematch, T0).unwrap();
    let score = table.match_score().unwrap();
    assert!(!score.complete());
    assert_eq!(score.coiffeur_slate().unwrap().filled(), 0);
    assert_eq!(
        view(&table, Viewer::Device)["table"]["coiffeurSlate"]["deals"],
        0
    );
}

#[test]
fn a_filled_cell_and_a_misfit_play_are_refused() {
    let mut table = pass_and_play(7);
    let first = table.bidding().unwrap().active_seat();
    let wrong = Action::ChooseCoiffeur {
        choice: CoiffeurChoice {
            cell: CoiffeurCell::Hearts,
            play: CoiffeurPlay::Obenabe,
        },
    };
    let refused = table.apply(Actor::Device, wrong, T0).unwrap_err();
    assert!(
        matches!(
            refused,
            Refusal::Conflict {
                code: "play-does-not-fit-cell",
                ..
            }
        ),
        "{refused:?}"
    );
    table
        .apply(Actor::Device, choose(CoiffeurCell::Hearts), T0)
        .unwrap();
    // Two deals later the same team chooses again.
    play_until(&mut table, |table| {
        table.match_score().unwrap().rounds().len() == 2 && table.board().is_none()
    });
    let chooser = table.bidding().unwrap().active_seat();
    assert_eq!(chooser % 2, first % 2, "the teams choose in turn");
    let refused = table
        .apply(Actor::Device, choose(CoiffeurCell::Hearts), T0)
        .unwrap_err();
    assert!(
        matches!(
            refused,
            Refusal::Conflict {
                code: "cell-filled",
                ..
            }
        ),
        "{refused:?}"
    );
}

#[test]
fn choose_coiffeur_is_refused_at_another_table() {
    let names: Vec<Option<String>> = ["Ana", "Ben", "Cleo", "Dan"]
        .into_iter()
        .map(|name| Some(name.to_owned()))
        .collect();
    let mut table = Table::local(
        Uuid::new_v4(),
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(Some(&names)).unwrap(),
            Variant::Schieber,
            true,
            false,
            2_500,
        ),
        TableSetup::seeded(1),
        T0,
    );
    let refused = table
        .apply(Actor::Device, choose(CoiffeurCell::Hearts), T0)
        .unwrap_err();
    assert!(
        matches!(
            refused,
            Refusal::Conflict {
                code: "coiffeur-choice-only-in-coiffeur",
                ..
            }
        ),
        "{refused:?}"
    );
}

#[test]
fn undo_in_a_slalom_keeps_the_tricks_order() {
    let mut table = (1..200)
        .map(solo)
        .find(|table| {
            table
                .bidding()
                .is_some_and(|bidding| bidding.active_seat() == 0)
        })
        .expect("a deal the human chooses");
    table
        .apply(Actor::Device, choose(CoiffeurCell::Slalom), T0)
        .unwrap();
    let seen = view(&table, Viewer::Device);
    let auction = seen["bidding"]["auction"].as_array().unwrap();
    assert_eq!(
        auction.last().unwrap()["callCode"],
        json!({"code": "call-coiffeur", "params": {"play": "SLALOM_TOP_DOWN"}}),
        "the call names the Slalom and its start, not the first trick's mode"
    );
    play_until(&mut table, |table| {
        table.board().is_some_and(|board| {
            board.completed_tricks() == 1
                && !board.reviewing_completed_trick()
                && board.active_seat() == 0
        })
    });
    assert_eq!(table.board().unwrap().trump(), Trump::BottomUp);
    table.apply(Actor::Device, next_move(&table), T0).unwrap();
    table.apply(Actor::Device, Action::Undo, T0).unwrap();
    let board = table.board().unwrap();
    assert_eq!((board.completed_tricks(), board.active_seat()), (1, 0));
    assert_eq!(
        board.trump(),
        Trump::BottomUp,
        "the second trick is still Undenufe"
    );
}

#[test]
fn the_snapshot_shows_the_slate_after_a_reload() {
    let mut table = pass_and_play(9);
    play_until(&mut table, |table| {
        table.match_score().unwrap().rounds().len() == 2 && table.board().is_none()
    });
    let score = table.match_score().unwrap();
    let played: Vec<(Team, CoiffeurCell)> = score
        .rounds()
        .iter()
        .map(|round| (round.declaring_team, round.coiffeur.unwrap().cell))
        .collect();
    let chooser = table.bidding().unwrap().active_seat();
    let seen = view(&table, Viewer::Seat(chooser));
    let slate = &seen["table"]["coiffeurSlate"];
    assert_eq!(slate["deals"], 2);
    for (team, cell) in &played {
        let row = if *team == Team::NorthSouth { 0 } else { 1 };
        assert!(slate["cells"][row][cell.index()].is_number(), "{slate}");
    }
    let open: Vec<String> =
        serde_json::from_value(seen["bidding"]["coiffeurOpen"].clone()).unwrap();
    assert_eq!(open.len(), 9, "the chooser's team played one cell");
    let mine = played
        .iter()
        .find(|(team, _)| (*team == Team::NorthSouth) == chooser.is_multiple_of(2))
        .unwrap()
        .1;
    assert!(
        !open.contains(
            &serde_json::to_value(mine)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        )
    );
    assert_eq!(
        slate["totals"][0].as_i64().unwrap() + slate["totals"][1].as_i64().unwrap(),
        { score.north_south() as i64 + score.east_west() as i64 }
    );
}

#[test]
fn a_coiffeur_lobby_has_no_target() {
    let mut lobby = Lobby::private("Ana".into(), None, Variant::Coiffeur);
    assert_eq!(lobby.target(), 0);
    let refused = lobby.set_target(0, 1_000).unwrap_err();
    assert!(
        matches!(
            refused,
            Refusal::Conflict {
                code: "invalid-target",
                ..
            }
        ),
        "{refused:?}"
    );
}
