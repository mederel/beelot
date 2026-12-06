//! Who sits where before and during a match. Seats are positions 0–3 in play order; North–South hold the even seats.

use std::time::Duration;

use beelot_game::card::{ClassicRules, KlaverjasRules, PilottaRules, SchieberRules, Variant};
use beelot_game::match_score::{default_target, default_target_for, targets_for};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use super::messages::{self as msg, Message};
use crate::Refusal;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TableKind {
    Local,
    Private,
    Public,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeatKind {
    Human,
    Bot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Connection {
    Connected,
    Disconnected {
        #[serde(with = "time::serde::rfc3339")]
        since: OffsetDateTime,
    },
    /// A bot plays the seat for the rest of the match.
    BotTakeover,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub name: String,
    pub kind: SeatKind,
    pub ready: bool,
    pub connection: Connection,
    pub account: Option<Uuid>,
    /// The player came back while a bot plays the seat and gets it at the next trick or deal (US-233).
    #[serde(default)]
    pub takeback: bool,
    /// The player is gone for good (a deleted account): the seat cannot be taken back.
    #[serde(default)]
    pub gone: bool,
    /// The avatar the player chose (US-235), one of `AVATARS`; none shows the initial of the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

impl Seat {
    pub fn human(name: String, account: Option<Uuid>) -> Self {
        Self {
            name,
            kind: SeatKind::Human,
            ready: false,
            connection: Connection::Connected,
            account,
            takeback: false,
            gone: false,
            avatar: None,
        }
    }

    pub fn bot(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            kind: SeatKind::Bot,
            ready: true,
            connection: Connection::BotTakeover,
            account: None,
            takeback: false,
            gone: false,
            avatar: None,
        }
    }

    /// Whether a bot decides for this seat: a bot's seat, or a human's a bot has taken over.
    pub fn played_by_bot(&self) -> bool {
        self.kind == SeatKind::Bot || self.connection == Connection::BotTakeover
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    WaitingForPlayers,
    InProgress,
}

/// The players a Differenzler table may have (US-222).
const DIFFERENZLER_PLAYERS: [usize; 2] = [3, 4];

fn four_players() -> usize {
    4
}

/// The avatars a human seat may wear (US-235); the page draws each one.
pub const AVATARS: [&str; 8] = [
    "bee", "fox", "owl", "cat", "bear", "frog", "penguin", "crown",
];

/// The avatar `value` names, or none for an empty or unknown name.
pub fn known_avatar(value: &str) -> Option<&'static str> {
    AVATARS.into_iter().find(|avatar| *avatar == value)
}

/// The bots of online tables.
const ONLINE_BOT_NAMES: [&str; 3] = ["Camille", "Luc", "Manon"];
/// The bots of local tables.
const LOCAL_BOT_NAMES: [&str; 4] = ["Camille", "Luc", "Manon", "Hugo"];
const MAX_NAME_LENGTH: usize = 30;

fn conflict(code: &'static str, message: Message) -> Refusal {
    Refusal::conflict(code, message)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lobby {
    seats: [Option<Seat>; 4],
    owner: usize,
    status: Status,
    variant: Variant,
    announcements: bool,
    all_trumps: bool,
    /// The rule set of a Klaverjas table (US-214); a table stored before it plays the Amsterdam rules.
    #[serde(default)]
    klaverjas_rules: KlaverjasRules,
    /// The rule set of a Pilotta table (US-217); a table stored before it plays the Cypriot rules.
    #[serde(default)]
    pilotta_rules: PilottaRules,
    /// The rule set of a Schieber table (US-220); multipliers on by default.
    #[serde(default)]
    schieber_rules: SchieberRules,
    /// How many play a Differenzler table, three or four (US-222); other variants ignore it.
    #[serde(default = "four_players")]
    differenzler_players: usize,
    /// The rule options of a Classic table (US-225); the classic rules at a table stored before them.
    #[serde(default)]
    classic_rules: ClassicRules,
    target: i32,
    turn_timer_seconds: u32,
    /// Whether people may watch the game (US-071); the owner of a private table allows it before the start.
    spectators: bool,
    /// Set for public tables only: bots take the empty seats once it passes.
    #[serde(with = "time::serde::rfc3339::option")]
    bot_fill_at: Option<OffsetDateTime>,
}

impl Lobby {
    fn open(owner: Seat, variant: Variant, bot_fill_at: Option<OffsetDateTime>) -> Self {
        Self {
            seats: [Some(owner), None, None, None],
            owner: 0,
            status: Status::WaitingForPlayers,
            variant,
            announcements: true,
            all_trumps: true,
            klaverjas_rules: KlaverjasRules::default(),
            pilotta_rules: PilottaRules::default(),
            schieber_rules: SchieberRules::default(),
            differenzler_players: four_players(),
            classic_rules: ClassicRules::default(),
            target: default_target(variant),
            turn_timer_seconds: 0,
            spectators: false,
            bot_fill_at,
        }
    }

    /// A table friends join with its invitation code; its owner sits North.
    pub fn private(owner_name: String, account: Option<Uuid>, variant: Variant) -> Self {
        Self::open(Seat::human(owner_name, account), variant, None)
    }

    /// A matchmaking table: bots take the empty seats once `bot_fill_at` passes.
    pub fn public(
        owner_name: String,
        account: Option<Uuid>,
        variant: Variant,
        bot_fill_at: OffsetDateTime,
    ) -> Self {
        Self::open(Seat::human(owner_name, account), variant, Some(bot_fill_at))
    }

    /// A solo or pass-and-play table, which starts at once.
    pub fn local(
        seats: [Seat; 4],
        variant: Variant,
        announcements: bool,
        all_trumps: bool,
        target: i32,
    ) -> Self {
        let count = variant.seat_count();
        let owner = seats[..count]
            .iter()
            .position(|seat| seat.kind == SeatKind::Human)
            .unwrap_or(0);
        // A two-seat variant sits the first two of the four seats.
        let mut slots = seats.map(Some);
        for slot in &mut slots[count..] {
            *slot = None;
        }
        Self {
            seats: slots,
            owner,
            status: Status::InProgress,
            variant,
            announcements,
            all_trumps,
            klaverjas_rules: KlaverjasRules::default(),
            pilotta_rules: PilottaRules::default(),
            schieber_rules: SchieberRules::default(),
            differenzler_players: four_players(),
            classic_rules: ClassicRules::default(),
            target,
            turn_timer_seconds: 0,
            spectators: false,
            bot_fill_at: None,
        }
    }

    pub fn seat(&self, position: usize) -> Option<&Seat> {
        self.seats.get(position).and_then(Option::as_ref)
    }

    /// Replaces the account of every seat by `change`'s answer: the accounts of a saved table are links, and back.
    pub fn map_accounts(&mut self, mut change: impl FnMut(Uuid) -> Uuid) {
        for seat in self.seats.iter_mut().flatten() {
            seat.account = seat.account.map(&mut change);
        }
    }

    /// Clears the account of every seat for which `forgotten` says so: the account is gone.
    pub fn forget_accounts(&mut self, forgotten: impl Fn(Uuid) -> bool) {
        for seat in self.seats.iter_mut().flatten() {
            if seat.account.is_some_and(&forgotten) {
                seat.account = None;
            }
        }
    }

    pub(crate) fn seat_mut(&mut self, position: usize) -> Option<&mut Seat> {
        self.seats.get_mut(position).and_then(Option::as_mut)
    }

    /// The occupied seats with their positions, in table order.
    pub fn occupied(&self) -> impl Iterator<Item = (usize, &Seat)> {
        self.seats
            .iter()
            .enumerate()
            .filter_map(|(position, seat)| seat.as_ref().map(|seat| (position, seat)))
    }

    pub fn owner(&self) -> usize {
        self.owner
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn variant(&self) -> Variant {
        self.variant
    }

    /// How many seats the table plays with: four, two for Klaberjass (US-219), and three or four for Differenzler
    /// (US-222). The lobby keeps four slots and uses the first of them.
    pub fn seat_count(&self) -> usize {
        if self.variant == Variant::Differenzler {
            self.differenzler_players
        } else {
            self.variant.seat_count()
        }
    }

    /// The players of a Differenzler table (US-222); four at any other table, where it changes nothing.
    pub fn differenzler_players(&self) -> usize {
        if self.variant == Variant::Differenzler {
            self.differenzler_players
        } else {
            four_players()
        }
    }

    /// A local table of the given number of players, chosen in the setup sheet (US-222): three or four. A table of
    /// three leaves the fourth seat empty.
    pub fn with_differenzler_players(mut self, players: usize) -> Self {
        if self.variant == Variant::Differenzler && DIFFERENZLER_PLAYERS.contains(&players) {
            self.differenzler_players = players;
            for slot in &mut self.seats[players..] {
                *slot = None;
            }
        }
        self
    }

    /// Before the game starts, the owner of a private Differenzler table chooses three or four players (US-222). Three
    /// is refused while the fourth seat is taken.
    pub fn set_differenzler_players(
        &mut self,
        position: usize,
        players: usize,
    ) -> Result<(), Refusal> {
        if self.variant != Variant::Differenzler {
            return Err(conflict(
                "player-count-only-in-differenzler",
                msg::PLAYER_COUNT_ONLY_IN_DIFFERENZLER,
            ));
        }
        if self.is_public() {
            return Err(conflict("public-player-count", msg::PUBLIC_PLAYER_COUNT));
        }
        self.owned_by(position, msg::OWNER_SETS_PLAYER_COUNT)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::PLAYER_COUNT_LOCKED));
        }
        if !DIFFERENZLER_PLAYERS.contains(&players) {
            return Err(conflict("invalid-player-count", msg::INVALID_PLAYER_COUNT));
        }
        if self.seats[players..].iter().any(Option::is_some) {
            return Err(conflict("too-many-seated", msg::TOO_MANY_SEATED));
        }
        self.differenzler_players = players;
        Ok(())
    }

    pub fn announcements(&self) -> bool {
        self.announcements
    }

    /// Whether bids may name tout-atout and sans-atout (US-063): only Contrée has them.
    pub fn all_trumps(&self) -> bool {
        self.variant == Variant::Contree && self.all_trumps
    }

    /// The rule set a Klaverjas table plays by (US-214); Amsterdams at any other table, where it changes nothing.
    pub fn klaverjas_rules(&self) -> KlaverjasRules {
        if self.variant == Variant::Klaverjas {
            self.klaverjas_rules
        } else {
            KlaverjasRules::default()
        }
    }

    /// The rule set a Pilotta table plays by (US-217); Pilotta at any other table, where it changes nothing.
    pub fn pilotta_rules(&self) -> PilottaRules {
        if self.variant == Variant::Pilotta {
            self.pilotta_rules
        } else {
            PilottaRules::default()
        }
    }

    /// The rule set a Schieber table plays by (US-220); the default at any other table, where it changes nothing.
    pub fn schieber_rules(&self) -> SchieberRules {
        if self.variant == Variant::Schieber {
            self.schieber_rules
        } else {
            SchieberRules::default()
        }
    }

    /// A local table with the given Schieber rule set, chosen in the setup sheet (US-220).
    pub fn with_schieber_rules(mut self, rules: SchieberRules) -> Self {
        self.schieber_rules = rules;
        self
    }

    /// A local table with the given Pilotta rule set, chosen in the setup sheet (US-217).
    pub fn with_pilotta_rules(mut self, rules: PilottaRules) -> Self {
        self.pilotta_rules = rules;
        self
    }

    /// A local table with the given Klaverjas rule set, chosen in the setup sheet (US-214).
    pub fn with_klaverjas_rules(mut self, rules: KlaverjasRules) -> Self {
        self.klaverjas_rules = rules;
        self
    }

    /// The rule options a Classic table plays by (US-225); the classic rules at any other table, where they change nothing.
    pub fn classic_rules(&self) -> ClassicRules {
        if self.variant == Variant::Classic {
            self.classic_rules
        } else {
            ClassicRules::default()
        }
    }

    /// A local table with the given Classic rule options, chosen in the setup sheet (US-225).
    pub fn with_classic_rules(mut self, rules: ClassicRules) -> Self {
        self.classic_rules = rules;
        self
    }

    /// The points the match is played to (US-062).
    pub fn target(&self) -> i32 {
        self.target
    }

    pub fn turn_timer_seconds(&self) -> u32 {
        self.turn_timer_seconds
    }

    pub fn bot_fill_at(&self) -> Option<OffsetDateTime> {
        self.bot_fill_at
    }

    pub fn is_public(&self) -> bool {
        self.bot_fill_at.is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.seats.iter().all(Option::is_none)
    }

    fn seated_count(&self) -> usize {
        self.seats.iter().filter(|seat| seat.is_some()).count()
    }

    fn seated(&self, position: usize) -> Result<&Seat, Refusal> {
        self.seat(position)
            .ok_or_else(|| conflict("not-seated", msg::NOT_SEATED))
    }

    fn seated_mut(&mut self, position: usize) -> Result<&mut Seat, Refusal> {
        self.seat_mut(position)
            .ok_or_else(|| conflict("not-seated", msg::NOT_SEATED))
    }

    fn waiting(&self) -> Result<(), Refusal> {
        match self.status {
            Status::WaitingForPlayers => Ok(()),
            Status::InProgress => Err(conflict("already-started", msg::ALREADY_STARTED)),
        }
    }

    fn owned_by(&self, position: usize, message: Message) -> Result<(), Refusal> {
        if self.owner == position && self.seat(position).is_some() {
            Ok(())
        } else {
            Err(conflict("owner-only", message))
        }
    }

    /// Seats a player in the first empty seat and returns it. The fourth player at a public table starts it.
    pub fn join(&mut self, name: String, account: Option<Uuid>) -> Result<usize, Refusal> {
        // Everyone left: the table is being removed, so nobody may sit down at it any more.
        if self.is_empty() {
            return Err(conflict("table-closed", msg::TABLE_CLOSED));
        }
        self.waiting()?;
        let position = self.seats[..self.seat_count()]
            .iter()
            .position(Option::is_none)
            .ok_or_else(|| conflict("table-full", msg::TABLE_FULL))?;
        self.seats[position] = Some(Seat::human(name, account));
        if self.is_public() && self.seated_count() == self.seat_count() {
            self.mark_everyone_ready();
            self.status = Status::InProgress;
        }
        Ok(position)
    }

    /// Frees a seat before the start; the owner's leaving hands the table to the first player still seated.
    pub fn leave(&mut self, position: usize) -> Result<(), Refusal> {
        self.seated(position)?;
        self.waiting()?;
        self.seats[position] = None;
        if self.owner == position
            && let Some(first) = self.seats.iter().position(Option::is_some)
        {
            self.owner = first;
        }
        Ok(())
    }

    /// Moves a waiting player to an empty seat, so players pick their partners before a private game starts.
    /// Returns the player's new position.
    pub fn choose_seat(&mut self, position: usize, to: usize) -> Result<usize, Refusal> {
        self.waiting()?;
        if self.is_public() {
            return Err(conflict("seats-assigned", msg::SEATS_ASSIGNED));
        }
        self.seated(position)?;
        if to >= self.seat_count() {
            return Err(conflict("no-such-seat", msg::NO_SUCH_SEAT));
        }
        if to == position {
            return Ok(to);
        }
        if self.seats[to].is_some() {
            return Err(conflict("seat-taken", msg::SEAT_TAKEN));
        }
        self.seats[to] = self.seats[position].take();
        if self.owner == position {
            self.owner = to;
        }
        Ok(to)
    }

    pub fn set_ready(&mut self, position: usize, ready: bool) -> Result<(), Refusal> {
        self.waiting()?;
        self.seated_mut(position)?.ready = ready;
        Ok(())
    }

    /// A player's avatar (US-235), at any time of the table: `None` takes it off. An unknown name is refused.
    pub fn set_avatar(&mut self, position: usize, avatar: Option<&str>) -> Result<(), Refusal> {
        let avatar = match avatar {
            None => None,
            Some(name) => Some(known_avatar(name).ok_or(Refusal::NotFound)?.to_owned()),
        };
        self.seated_mut(position)?.avatar = avatar;
        Ok(())
    }

    pub fn start(&mut self, position: usize) -> Result<(), Refusal> {
        self.owned_by(position, msg::OWNER_STARTS)?;
        self.waiting()?;
        if self.seated_count() != self.seat_count() || self.occupied().any(|(_, seat)| !seat.ready)
        {
            return Err(conflict("not-ready", msg::FOUR_READY_PLAYERS));
        }
        self.status = Status::InProgress;
        Ok(())
    }

    pub fn start_with_bots(&mut self, position: usize) -> Result<(), Refusal> {
        self.owned_by(position, msg::OWNER_STARTS)?;
        self.waiting()?;
        if self.occupied().any(|(_, seat)| !seat.ready) {
            return Err(conflict("not-ready", msg::READY_FOR_BOTS));
        }
        self.seat_bots_and_start();
        Ok(())
    }

    /// Starts a waiting public table with bots in the empty seats once its deadline has passed; true when it did.
    pub fn fill_with_bots_if_due(&mut self, now: OffsetDateTime) -> bool {
        let due = matches!(self.bot_fill_at, Some(at) if at <= now);
        if !due || self.is_empty() || self.status != Status::WaitingForPlayers {
            return false;
        }
        self.mark_everyone_ready();
        self.seat_bots_and_start();
        true
    }

    fn seat_bots_and_start(&mut self) {
        let mut names = ONLINE_BOT_NAMES.iter();
        let count = self.seat_count();
        for seat in self.seats[..count].iter_mut().filter(|seat| seat.is_none()) {
            *seat = Some(Seat::bot(names.next().expect("three bots at most")));
        }
        self.status = Status::InProgress;
    }

    fn mark_everyone_ready(&mut self) {
        for seat in self.seats.iter_mut().flatten() {
            seat.ready = true;
        }
    }

    pub fn disconnect(&mut self, position: usize, now: OffsetDateTime) -> Result<(), Refusal> {
        let seat = self.seated_mut(position)?;
        if seat.connection != Connection::BotTakeover {
            seat.connection = Connection::Disconnected { since: now };
        }
        // A player who leaves again before the bot gave the seat back no longer waits for it.
        seat.takeback = false;
        Ok(())
    }

    pub fn reconnect(&mut self, position: usize) -> Result<(), Refusal> {
        let seat = self.seated_mut(position)?;
        if seat.connection == Connection::BotTakeover {
            // The bot keeps playing until the next trick or deal, when the player gets the seat back (US-233).
            if seat.kind == SeatKind::Bot || seat.gone {
                return Err(conflict("bot-took-over", msg::BOT_TOOK_OVER));
            }
            seat.takeback = true;
            return Ok(());
        }
        seat.connection = Connection::Connected;
        Ok(())
    }

    /// Gives back to their players the seats a bot took over and whose player came back; returns the positions.
    pub fn take_back_seats(&mut self) -> Vec<usize> {
        let mut back = Vec::new();
        for (position, seat) in self.seats.iter_mut().enumerate() {
            if let Some(seat) = seat
                && seat.takeback
            {
                seat.takeback = false;
                seat.connection = Connection::Connected;
                back.push(position);
            }
        }
        back
    }

    /// Hands to a bot every seat disconnected for at least `timeout`; returns the positions that changed.
    pub fn replace_expired_disconnections(
        &mut self,
        now: OffsetDateTime,
        timeout: Duration,
    ) -> Vec<usize> {
        let mut changed = Vec::new();
        for (position, seat) in self.seats.iter_mut().enumerate() {
            if let Some(seat) = seat
                && let Connection::Disconnected { since } = seat.connection
                && since + timeout <= now
            {
                seat.connection = Connection::BotTakeover;
                seat.takeback = false;
                changed.push(position);
            }
        }
        changed
    }

    /// Whether every seat of the table was taken by a human, so that a match played here is between humans only.
    pub fn humans_only(&self) -> bool {
        self.seated_count() == self.seat_count()
            && self
                .occupied()
                .all(|(_, seat)| seat.kind == SeatKind::Human)
    }

    /// A bot plays the seat, under the given name, for the rest of the match: the player is gone for good.
    pub fn hand_to_bot(&mut self, position: usize, name: &str) -> Result<(), Refusal> {
        let seat = self.seated_mut(position)?;
        seat.name = name.to_owned();
        seat.connection = Connection::BotTakeover;
        seat.takeback = false;
        seat.gone = true;
        Ok(())
    }

    pub fn set_turn_timer(&mut self, position: usize, seconds: u32) -> Result<(), Refusal> {
        self.owned_by(position, msg::OWNER_SETS_TIMER)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::TIMER_LOCKED));
        }
        if !matches!(seconds, 0 | 30 | 60) {
            return Err(conflict("invalid-turn-timer", msg::TIMER_CHOICES));
        }
        self.turn_timer_seconds = seconds;
        Ok(())
    }

    pub fn spectators(&self) -> bool {
        self.spectators
    }

    /// Before the game starts, the owner of a private table may allow people to watch.
    pub fn set_spectators(&mut self, position: usize, on: bool) -> Result<(), Refusal> {
        if self.is_public() {
            return Err(conflict("public-spectators", msg::PUBLIC_SPECTATORS));
        }
        self.owned_by(position, msg::OWNER_SETS_SPECTATORS)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::SPECTATORS_LOCKED));
        }
        self.spectators = on;
        Ok(())
    }

    /// Before the game starts, the owner of a private table may turn announcements off.
    pub fn set_announcements(&mut self, position: usize, on: bool) -> Result<(), Refusal> {
        if self.is_public() {
            return Err(conflict("public-announcements", msg::PUBLIC_ANNOUNCEMENTS));
        }
        self.owned_by(position, msg::OWNER_SETS_ANNOUNCEMENTS)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::ANNOUNCEMENTS_LOCKED));
        }
        self.announcements = on;
        Ok(())
    }

    /// Before the game starts, the owner of a private table may turn tout-atout and sans-atout off.
    pub fn set_all_trumps(&mut self, position: usize, on: bool) -> Result<(), Refusal> {
        if self.is_public() {
            return Err(conflict("public-all-trumps", msg::PUBLIC_ALL_TRUMPS));
        }
        self.owned_by(position, msg::OWNER_SETS_ALL_TRUMPS)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::ALL_TRUMPS_LOCKED));
        }
        self.all_trumps = on;
        Ok(())
    }

    /// Before the game starts, the owner of a private table may choose the Pilotta rule set (US-217).
    pub fn set_pilotta_rules(
        &mut self,
        position: usize,
        rules: PilottaRules,
    ) -> Result<(), Refusal> {
        if self.is_public() {
            return Err(conflict("public-pilotta-rules", msg::PUBLIC_PILOTTA_RULES));
        }
        self.owned_by(position, msg::OWNER_SETS_PILOTTA_RULES)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::PILOTTA_RULES_LOCKED));
        }
        self.pilotta_rules = rules;
        Ok(())
    }

    /// Before the game starts, the owner of a private table may choose the Schieber rule set (US-220). A target the new
    /// rule set does not offer falls back to its default.
    pub fn set_schieber_rules(
        &mut self,
        position: usize,
        rules: SchieberRules,
    ) -> Result<(), Refusal> {
        if self.is_public() {
            return Err(conflict(
                "public-schieber-rules",
                msg::PUBLIC_SCHIEBER_RULES,
            ));
        }
        self.owned_by(position, msg::OWNER_SETS_SCHIEBER_RULES)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::SCHIEBER_RULES_LOCKED));
        }
        self.schieber_rules = rules;
        if !targets_for(self.variant, self.schieber_rules()).contains(&self.target) {
            self.target = default_target_for(self.variant, self.schieber_rules());
        }
        Ok(())
    }

    /// Before the game starts, the owner of a private table may choose the Klaverjas rule set (US-214).
    pub fn set_klaverjas_rules(
        &mut self,
        position: usize,
        rules: KlaverjasRules,
    ) -> Result<(), Refusal> {
        if self.is_public() {
            return Err(conflict(
                "public-klaverjas-rules",
                msg::PUBLIC_KLAVERJAS_RULES,
            ));
        }
        self.owned_by(position, msg::OWNER_SETS_KLAVERJAS_RULES)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::KLAVERJAS_RULES_LOCKED));
        }
        self.klaverjas_rules = rules;
        Ok(())
    }

    /// Before the game starts, the owner of a private table may choose the Classic rule options (US-225).
    pub fn set_classic_rules(
        &mut self,
        position: usize,
        rules: ClassicRules,
    ) -> Result<(), Refusal> {
        if self.is_public() {
            return Err(conflict("public-classic-rules", msg::PUBLIC_CLASSIC_RULES));
        }
        self.owned_by(position, msg::OWNER_SETS_CLASSIC_RULES)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::CLASSIC_RULES_LOCKED));
        }
        self.classic_rules = rules;
        Ok(())
    }

    /// Before the game starts, the owner of a private table may choose the match target.
    pub fn set_target(&mut self, position: usize, target: i32) -> Result<(), Refusal> {
        if self.is_public() {
            return Err(conflict("public-target", msg::PUBLIC_TARGET));
        }
        self.owned_by(position, msg::OWNER_SETS_TARGET)?;
        if self.status != Status::WaitingForPlayers {
            return Err(conflict("settings-locked", msg::TARGET_LOCKED));
        }
        self.target = valid_target_for(self.variant, self.schieber_rules(), target)?;
        Ok(())
    }
}

/// A match target players may choose: 500, 1,000, 1,500 or 2,000 points, and in Bazar Blot 101, 151, 201 or 301
/// (US-216).
pub fn valid_target(variant: Variant, target: i32) -> Result<i32, Refusal> {
    valid_target_for(variant, SchieberRules::default(), target)
}

/// [`valid_target`] under a Schieber rule set: Schieber's targets depend on the multipliers (US-220).
pub fn valid_target_for(
    variant: Variant,
    schieber: SchieberRules,
    target: i32,
) -> Result<i32, Refusal> {
    if targets_for(variant, schieber).contains(&target) {
        Ok(target)
    } else if variant == Variant::Differenzler {
        // Like Coiffeur, the match has no target: its lobby holds 0 and takes no other.
        if target == 0 {
            return Ok(0);
        }
        Err(conflict("invalid-target", msg::DIFFERENZLER_NO_TARGET))
    } else if variant == Variant::Coiffeur {
        // A Coiffeur match has no target: its lobby holds 0 and takes no other.
        if target == 0 {
            return Ok(0);
        }
        Err(conflict("invalid-target", msg::COIFFEUR_NO_TARGET))
    } else if variant == Variant::Schieber && schieber.multipliers {
        Err(conflict("invalid-target", msg::SCHIEBER_TARGET_CHOICES))
    } else if variant == Variant::Schieber {
        Err(conflict(
            "invalid-target",
            msg::SCHIEBER_SINGLE_TARGET_CHOICES,
        ))
    } else if variant == Variant::BazarBlot {
        Err(conflict("invalid-target", msg::BAZAR_BLOT_TARGET_CHOICES))
    } else if variant == Variant::Pilotta {
        Err(conflict("invalid-target", msg::PILOTTA_TARGET_CHOICES))
    } else {
        Err(conflict("invalid-target", msg::TARGET_CHOICES))
    }
}

/// Trims a player's name: it is required, and 30 characters at most.
pub fn required_name(name: &str) -> Result<String, Refusal> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(conflict("name-required", msg::NAME_REQUIRED));
    }
    if trimmed.chars().count() > MAX_NAME_LENGTH {
        return Err(conflict("name-too-long", msg::NAME_TOO_LONG));
    }
    Ok(trimmed.to_owned())
}

/// The seats of a local table. With no names, a solo table: `You` against three bots. With four entries, a
/// pass-and-play table: the named seats are the humans sharing the device, and bots take the blank ones.
pub fn local_seats(seats: Option<&[Option<String>]>) -> Result<[Seat; 4], Refusal> {
    let Some(names) = seats else {
        return Ok([
            Seat::human("You".into(), None),
            Seat::bot("Camille"),
            Seat::bot("Luc"),
            Seat::bot("Manon"),
        ]);
    };
    if names.len() != 4 {
        return Err(conflict("four-seats", msg::FOUR_SEATS));
    }
    let human = |name: &Option<String>| {
        name.as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
    };
    let humans: Vec<String> = names.iter().filter_map(human).collect();
    if humans.len() < 2 {
        return Err(conflict("two-players", msg::TWO_PLAYERS));
    }
    if humans
        .iter()
        .any(|name| name.chars().count() > MAX_NAME_LENGTH)
    {
        return Err(conflict("name-too-long", msg::NAME_TOO_LONG));
    }
    let mut lower: Vec<String> = humans.iter().map(|name| name.to_lowercase()).collect();
    lower.sort();
    lower.dedup();
    if lower.len() < humans.len() {
        return Err(conflict("different-names", msg::DIFFERENT_NAMES));
    }
    let mut bots = LOCAL_BOT_NAMES
        .iter()
        .filter(|bot| !humans.iter().any(|name| name.eq_ignore_ascii_case(bot)));
    let seats: Vec<Seat> = names
        .iter()
        .map(|name| match human(name) {
            Some(name) => Seat::human(name, None),
            None => Seat::bot(bots.next().expect("four bot names for at most two bots")),
        })
        .collect();
    Ok(seats.try_into().expect("four seats"))
}

#[cfg(test)]
#[path = "seats_tests.rs"]
mod tests;
