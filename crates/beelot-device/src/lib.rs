//! A solo or pass-and-play table on the device (US-303, ADR-009): the rules of `beelot-table`, the view of
//! `beelot-view`, and no I/O. The apps call `act` and `snapshot` with the JSON the web client already sends and reads.

use beelot_game::Difficulty;
use beelot_game::Variant;
use beelot_table::seats::{Lobby, local_seats};
use beelot_table::{Action, Actor, Hint, Refusal, Table, TableSetup};
use beelot_view::{Snapshot, Viewer};
use time::OffsetDateTime;
use uuid::Uuid;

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

    /// A hint for the human in charge of the table.
    pub fn hint(&self) -> Result<Hint, Refusal> {
        self.table.hint(Actor::Device)
    }

    /// The table, for the rules' own checks (the number of entries, whether a match ended).
    pub fn table(&self) -> &Table {
        &self.table
    }
}
