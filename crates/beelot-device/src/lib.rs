//! A solo or pass-and-play table on the device (US-303, ADR-009): the rules of `beelot-table`, the view of
//! `beelot-view`, and no I/O. The apps call `act` and `snapshot` with the JSON the web client already sends and reads.

use beelot_game::{Difficulty, Trump, Variant};
use beelot_table::seats::{Lobby, local_seats};
use beelot_table::{Action, Actor, Hint, Refusal, Table, TableSetup};
use beelot_view::{Snapshot, Viewer};
use std::time::{Duration, Instant};

use time::OffsetDateTime;
use uuid::Uuid;

/// One accepted action: how long it took, and how many bot turns it let play (the bots' turns after it).
#[derive(Debug, Clone, Copy)]
pub struct Turn {
    pub elapsed: Duration,
    pub bot_turns: usize,
}

/// One local table: a seeded deal that the human at seat 0 plays against the bots (or with others, pass-and-play).
pub struct LocalGame {
    table: Table,
}

impl LocalGame {
    /// A new table, dealt at once. The same seed and the same actions give the same table.
    pub fn new(
        seed: i64,
        difficulty: Difficulty,
        variant: Variant,
        now: OffsetDateTime,
    ) -> Result<Self, Refusal> {
        let seats = local_seats(None)?;
        let lobby = Lobby::local(seats, variant, false, false, 1000);
        let table = Table::local(
            Uuid::nil(),
            difficulty,
            lobby,
            TableSetup::seeded(seed),
            now,
        );
        Ok(Self { table })
    }

    /// Applies one action, the way the web client's `/actions` call does.
    pub fn act(&mut self, action: Action, now: OffsetDateTime) -> Result<Snapshot, Refusal> {
        self.table.apply(Actor::Device, action, now)?;
        Ok(self.snapshot(now))
    }

    /// The view of the table as the device's player sees it.
    pub fn snapshot(&self, now: OffsetDateTime) -> Snapshot {
        beelot_view::snapshot(&self.table, Viewer::Device, now)
    }

    /// Plays the match to its end, the human at seat 0 taking the first legal card or the first contract offered, within
    /// a budget of actions. Returns each accepted action with its time and its bot turns (for the timing example and
    /// the tests: the length is the number of accepted actions).
    pub fn play_match(&mut self, now: OffsetDateTime) -> Vec<Turn> {
        let mut times = Vec::new();
        let mut stuck = 0;
        while times.len() < 2000 && stuck <= 20 {
            let mut candidates: Vec<Action> = Vec::new();
            if let Some(board) = self.table.board() {
                for card in board.legal_cards(0) {
                    let rank = card.rank.label().to_string();
                    candidates.push(Action::Card {
                        rank,
                        suit: card.suit,
                        declare: None,
                    });
                }
            }
            if self.table.bidding().is_some() {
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
                let before = self.table.entries().len();
                let started = Instant::now();
                if self.act(action, now).is_ok() && self.table.entries().len() > before {
                    let bot_turns = self.table.entries()[before..]
                        .iter()
                        .filter(|entry| format!("{:?}", entry.event).contains("by_bot: true"))
                        .count();
                    times.push(Turn {
                        elapsed: started.elapsed(),
                        bot_turns,
                    });
                    moved = true;
                    break;
                }
            }
            stuck = if moved { 0 } else { stuck + 1 };
            if self
                .table
                .match_score()
                .is_some_and(|score| score.complete())
            {
                break;
            }
        }
        times
    }

    /// A hint for the human in charge of the table.
    pub fn hint(&self) -> Result<Hint, Refusal> {
        self.table.hint(Actor::Device)
    }

    /// The table, for the rules' own checks (the number of entries, whether a match ended).
    pub fn table(&self) -> &Table {
        &self.table
    }
}
