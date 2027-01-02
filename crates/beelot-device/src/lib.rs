//! A solo or pass-and-play table on the device (US-303, ADR-009): the rules of `beelot-table`, the view of
//! `beelot-view`, and no I/O. The apps call `act` and `snapshot` with the JSON the web client already sends and reads.

use beelot_game::{Difficulty, Trump, Variant};
use beelot_table::seats::{Lobby, local_seats};
use beelot_table::{Action, Actor, Hint, Refusal, Table, TableSetup};
use beelot_view::{Snapshot, Viewer};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

use time::OffsetDateTime;
use uuid::Uuid;

pub mod store;
pub use store::{Failure, Store};

/// One accepted action: how long it took, and how many bot turns it let play (the bots' turns after it).
#[derive(Debug, Clone, Copy)]
pub struct Turn {
    pub elapsed: Duration,
    pub bot_turns: usize,
}

/// A local table as saved on the device (US-306): the deal's seed and settings, and every accepted action with its
/// time. Resuming replays the actions, so the bots' turns come back the same way (see `LocalGame::resume`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedGame {
    #[serde(default = "nil_id")]
    pub id: Uuid,
    pub seed: i64,
    pub difficulty: Difficulty,
    pub variant: Variant,
    #[serde(default)]
    pub announcements: bool,
    #[serde(default)]
    pub all_trumps: bool,
    #[serde(default = "default_target")]
    pub target: i32,
    /// The bots of a replay test (see `LocalGame::new_unbounded`); the app's games never set it.
    #[serde(default)]
    pub unbounded: bool,
    pub created_ns: i128,
    pub actions: Vec<SavedAction>,
}

fn nil_id() -> Uuid {
    Uuid::nil()
}

fn default_target() -> i32 {
    1000
}

/// What a new local table is made of: its id, its deal and its rules. The web client's table calls name the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalSetup {
    pub id: Uuid,
    pub seed: i64,
    pub difficulty: Difficulty,
    pub variant: Variant,
    pub announcements: bool,
    pub all_trumps: bool,
    pub target: i32,
}

/// One accepted action of a saved game, with the time it was accepted (Unix nanoseconds).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedAction {
    pub at_ns: i128,
    pub action: Action,
}

/// Why a saved game cannot be resumed: a time out of range, or an action the rules now refuse.
#[derive(Debug)]
pub enum ResumeError {
    BadTime,
    Refused(Refusal),
}

/// One local table: a seeded deal that the human at seat 0 plays against the bots (or with others, pass-and-play).
pub struct LocalGame {
    table: Table,
    setup: LocalSetup,
    created: OffsetDateTime,
    log: Vec<(OffsetDateTime, Action)>,
    /// Whether the bots are the unbounded Challenging strategy (replay tests only, see `new_unbounded`).
    unbounded: bool,
}

impl LocalGame {
    /// A new table with the default rules and the nil id, dealt at once. The same seed and actions give the same table.
    pub fn new(
        seed: i64,
        difficulty: Difficulty,
        variant: Variant,
        now: OffsetDateTime,
    ) -> Result<Self, Refusal> {
        Self::start(
            LocalSetup {
                id: Uuid::nil(),
                seed,
                difficulty,
                variant,
                announcements: false,
                all_trumps: false,
                target: 1000,
            },
            now,
        )
    }

    /// A new Challenging table whose bots have no time budget, so the same seed replays the same game on any machine. For
    /// the replay tests only: the app plays the budgeted bot.
    pub fn new_unbounded(
        seed: i64,
        variant: Variant,
        now: OffsetDateTime,
    ) -> Result<Self, Refusal> {
        Self::start_with(
            LocalSetup {
                id: Uuid::nil(),
                seed,
                difficulty: Difficulty::Challenging,
                variant,
                announcements: false,
                all_trumps: false,
                target: 1000,
            },
            true,
            now,
        )
    }

    /// A new table as `setup` says, dealt at once.
    pub fn start(setup: LocalSetup, now: OffsetDateTime) -> Result<Self, Refusal> {
        Self::start_with(setup, false, now)
    }

    fn start_with(
        setup: LocalSetup,
        unbounded: bool,
        now: OffsetDateTime,
    ) -> Result<Self, Refusal> {
        let seats = local_seats(None)?;
        let lobby = Lobby::local(
            seats,
            setup.variant,
            setup.announcements,
            setup.all_trumps,
            setup.target,
        );
        let mut table_setup = TableSetup::seeded(setup.seed);
        if unbounded {
            table_setup =
                table_setup.with_strategy(beelot_game::bot::strategies::unbounded_challenging());
        }
        let table = Table::local(setup.id, setup.difficulty, lobby, table_setup, now);
        Ok(Self {
            table,
            setup,
            created: now,
            log: Vec::new(),
            unbounded,
        })
    }

    /// The table's id, as the snapshot names it.
    pub fn id(&self) -> Uuid {
        self.setup.id
    }

    /// Applies one action, the way the web client's `/actions` call does. An accepted action is kept for `save`.
    pub fn act(&mut self, action: Action, now: OffsetDateTime) -> Result<Snapshot, Refusal> {
        self.table.apply(Actor::Device, action.clone(), now)?;
        self.log.push((now, action));
        Ok(self.snapshot(now))
    }

    /// The game as it is now, for the device's private storage.
    pub fn save(&self) -> SavedGame {
        SavedGame {
            id: self.setup.id,
            seed: self.setup.seed,
            difficulty: self.setup.difficulty,
            variant: self.setup.variant,
            announcements: self.setup.announcements,
            all_trumps: self.setup.all_trumps,
            target: self.setup.target,
            unbounded: self.unbounded,
            created_ns: self.created.unix_timestamp_nanos(),
            actions: self
                .log
                .iter()
                .map(|(at, action)| SavedAction {
                    at_ns: at.unix_timestamp_nanos(),
                    action: action.clone(),
                })
                .collect(),
        }
    }

    /// Rebuilds a saved game by replaying its actions at their times. Fails if a time is out of range or a rule now
    /// refuses an action, which a saved game never has unless it was edited.
    pub fn resume(saved: &SavedGame) -> Result<Self, ResumeError> {
        let created = OffsetDateTime::from_unix_timestamp_nanos(saved.created_ns)
            .map_err(|_| ResumeError::BadTime)?;
        let mut game = Self::start_with(
            LocalSetup {
                id: saved.id,
                seed: saved.seed,
                difficulty: saved.difficulty,
                variant: saved.variant,
                announcements: saved.announcements,
                all_trumps: saved.all_trumps,
                target: saved.target,
            },
            saved.unbounded,
            created,
        )
        .map_err(ResumeError::Refused)?;
        for entry in &saved.actions {
            let at = OffsetDateTime::from_unix_timestamp_nanos(entry.at_ns)
                .map_err(|_| ResumeError::BadTime)?;
            game.act(entry.action.clone(), at)
                .map_err(ResumeError::Refused)?;
        }
        Ok(game)
    }

    /// The view of the table as the device's player sees it.
    pub fn snapshot(&self, now: OffsetDateTime) -> Snapshot {
        beelot_view::snapshot(&self.table, Viewer::Device, now)
    }

    /// Plays the match to its end, the human at seat 0 taking the first legal card or the first contract offered, within
    /// a budget of actions. Returns each accepted action with its time and its bot turns.
    pub fn play_match(&mut self, now: OffsetDateTime) -> Vec<Turn> {
        self.play_for(now, 2000)
    }

    /// Plays at most `max` accepted actions of the match, stopping early at its end or when nothing is accepted.
    pub fn play_for(&mut self, now: OffsetDateTime, max: usize) -> Vec<Turn> {
        let mut times = Vec::new();
        let mut stuck = 0;
        while times.len() < max && stuck <= 20 {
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
