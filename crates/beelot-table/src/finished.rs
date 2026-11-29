//! A finished match, as a table hands it over for the history.

use beelot_game::differenzler::Standing;
use beelot_game::scoring::RoundSummary;
use beelot_game::{Difficulty, Team, Variant};
use time::OffsetDateTime;
use uuid::Uuid;

/// The name a seat takes once its player's account is deleted.
pub const DELETED_PLAYER: &str = "Deleted player";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Solo,
    Private,
    Public,
}

/// A seat, with the account of the signed-in player who took it (none for a guest or a bot).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishedSeat {
    pub account: Option<Uuid>,
    pub name: String,
    pub bot: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FinishedMatch {
    pub id: Uuid,
    pub ended_at: OffsetDateTime,
    pub mode: Mode,
    pub variant: Variant,
    pub difficulty: Option<Difficulty>,
    pub north_south_score: i32,
    pub east_west_score: i32,
    /// `None` in an individual match (US-222).
    pub winning_team: Option<Team>,
    /// An individual match: the seats in place order; empty in a team match.
    pub standings: Vec<Standing>,
    /// In play order, North first.
    pub seats: Vec<FinishedSeat>,
    pub rounds: Vec<RoundSummary>,
    pub announcements: bool,
    /// Whether bids could name tout-atout and sans-atout; never in Classic.
    pub all_trumps: bool,
    pub target: i32,
    /// How many cards the solo player took back (US-146); never more than the table allows.
    pub undos: u32,
}

impl FinishedMatch {
    pub fn has_signed_in_player(&self) -> bool {
        self.seats.iter().any(|seat| seat.account.is_some())
    }
}
