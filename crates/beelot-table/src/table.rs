//! One table: its seats, the auction or the card play, the match score, and the bots that play their turns. Solo,
//! pass-and-play and online tables are all this one model; they differ by their seats and their kind.
//!
//! A table changes only through its events (ADR-006): a command is checked, the bots take their turns, and each change is
//! an [`Event`] that `apply_event` applies and the table keeps. Rebuilding a table from its origin and its events
//! ([`Table::replay`]) runs no bot and draws no random number.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::Duration;

use beelot_game::bidding::AuctionDecision;
use beelot_game::bidding::{AuctionView, BiddingState};
use beelot_game::board::{GameBoard, PlayView};
use beelot_game::bot::hints::{
    AuctionReason, CardReason, WhyNot, WhyNotCall, auction_hint, card_hint, explain_call,
    explain_card, legal_calls,
};
use beelot_game::bot::mistake::{Draw, Mistake};
use beelot_game::bot::replay::ReplayedTrick;
use beelot_game::bot::review::{PlayReason, play_reasons};
use beelot_game::bot::style::Style;
use beelot_game::bot::{BotStrategy, strategies};
use beelot_game::match_score::MatchScore;
use beelot_game::{Card, Difficulty, GameError, RandomSource, Rank, SplitMix64, Variant};
use time::OffsetDateTime;
use uuid::Uuid;

use super::actions::Action;
use super::daily::DailyResult;
use super::event::{Entry, Event, Origin};
use super::finished::{DELETED_PLAYER, FinishedMatch, FinishedSeat, Mode, RoundHand};
use super::hints::CardView;
use super::hints::{BidHint, Hint};
use super::messages::{self as msg, Message};
use super::observer::{NoObserver, Observer};
use super::reactions::{Reaction, Reactions};
use super::seats::{Connection, Lobby, Seat, SeatKind, Status, TableKind};
use super::tutorial::{self, Tutorial};
use crate::Refusal;

/// Draws the seed of each new deal, or of the draw of a match's first dealer.
pub type SeedSource = Arc<dyn Fn() -> i64 + Send + Sync>;

/// A seed from the operating system's generator: production deals need no reproducibility.
fn os_seed() -> i64 {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes).expect("the operating system's random generator");
    i64::from_ne_bytes(bytes)
}

/// How a table deals and which strategy its bots play. Production deals from seeds drawn from the operating system's
/// generator; each seed is kept in the event of its deal, so the deal can be dealt again.
#[derive(Clone)]
pub struct TableSetup {
    seeds: SeedSource,
    /// Draws the first dealer of each match; without one, a match starts with `FIRST_DEALER`, so that seeded
    /// tables keep the deals the tests replay.
    first_dealer: Option<SeedSource>,
    /// Draws the bots' playing styles of each match (US-239), apart from the deals; without one, every bot plays
    /// balanced.
    style_seeds: Option<SeedSource>,
    strategy: Option<&'static dyn BotStrategy>,
    reactions: Arc<AtomicU64>,
    observer: Arc<dyn Observer>,
}

impl Default for TableSetup {
    fn default() -> Self {
        Self {
            seeds: Arc::new(os_seed),
            first_dealer: Some(Arc::new(os_seed)),
            style_seeds: Some(Arc::new(os_seed)),
            strategy: None,
            reactions: Arc::default(),
            observer: Arc::new(NoObserver),
        }
    }
}

impl TableSetup {
    /// Deals from seeds derived from `seed`, one per deal, so tests replay the same deals.
    pub fn seeded(seed: i64) -> Self {
        let deals = Arc::new(AtomicI64::new(0));
        Self {
            seeds: Arc::new(move || {
                let deal = deals.fetch_add(1, Ordering::Relaxed);
                seed.wrapping_mul(1_000_003).wrapping_add(deal)
            }),
            first_dealer: None,
            style_seeds: None,
            strategy: None,
            reactions: Arc::default(),
            observer: Arc::new(NoObserver),
        }
    }

    /// Draws the first dealer of each match from seeds derived from `seed`, one per match, so the same seed gives
    /// the same first dealers (US-139). Tables made with `seeded` alone keep North as the first to speak.
    pub fn with_seeded_first_dealer(mut self, seed: i64) -> Self {
        let matches = Arc::new(AtomicI64::new(0));
        self.first_dealer = Some(Arc::new(move || {
            let started = matches.fetch_add(1, Ordering::Relaxed);
            seed.wrapping_mul(2_000_033).wrapping_add(started)
        }));
        self
    }

    /// Each deal's seed comes from `seeds`.
    pub fn with_seed_source(mut self, seeds: SeedSource) -> Self {
        self.seeds = seeds;
        self
    }

    /// Each match's first dealer is drawn from a seed of `seeds`.
    pub fn with_first_dealer_source(mut self, seeds: SeedSource) -> Self {
        self.first_dealer = Some(seeds);
        self
    }

    /// The bots' styles of each match are drawn from a seed of `seeds`.
    pub fn with_style_source(mut self, seeds: SeedSource) -> Self {
        self.style_seeds = Some(seeds);
        self
    }

    /// Reactions take their sequence numbers from this counter, shared by every table.
    pub fn with_reaction_sequence(mut self, sequence: Arc<AtomicU64>) -> Self {
        self.reactions = sequence;
        self
    }

    /// The table tells `observer` when a match begins and ends.
    pub fn with_observer(mut self, observer: Arc<dyn Observer>) -> Self {
        self.observer = observer;
        self
    }

    /// The bots play this strategy instead of the table's own.
    pub fn with_strategy(mut self, strategy: &'static dyn BotStrategy) -> Self {
        self.strategy = Some(strategy);
        self
    }
}

/// Who acts: an online player in their seat, or the one device of a local table, which acts for the human whose
/// turn it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Actor {
    Seat(usize),
    Device,
    /// Someone watching an online table: they see what the table shows, never a hand, and can do nothing.
    Spectator,
}

/// A signed-in player who walked out of a public match between humans: a bot took their seat after a disconnection
/// that outlasted the reconnection delay (US-231).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leaver {
    pub account: Uuid,
    pub match_id: Uuid,
    pub at: OffsetDateTime,
}

/// A seat that went to a bot or came back to its player (US-233): the table announces it for a short while.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handover {
    pub position: usize,
    /// True when a bot took the seat, false when its player took it back.
    pub to_bot: bool,
    pub at: OffsetDateTime,
}

/// How long a handover is announced.
pub const HANDOVER_KEPT_FOR: time::Duration = time::Duration::seconds(30);

/// What an accepted change leaves for the caller: a match to hand to the history, a daily round to score, or a table
/// to remove.
#[derive(Debug, Default)]
pub struct Outcome {
    pub finished: Option<FinishedMatch>,
    /// Signed-in players whose seat a bot took over during a public match between humans (US-231).
    pub leavers: Vec<Leaver>,
    pub daily: Option<DailyResult>,
    pub removed: bool,
}

/// How many cards a solo player may take back in one match, and for how long after playing one (US-146).
pub const UNDO_LIMIT: u32 = 3;
const UNDO_WINDOW: time::Duration = time::Duration::seconds(8);

/// A mistake a Relaxed bot made in the round, as the review names it (US-240).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordedMistake {
    pub mistake: Mistake,
    pub seat: usize,
    pub step: MistakeStep,
}

/// Where a mistake was made: a call of the auction, or a card at a place of the round's tricks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MistakeStep {
    Bid,
    Card { trick: usize, position: usize },
}

/// The board as it was just before the solo player's last card, with the moment that card was played.
#[derive(Debug, Clone)]
struct UndoPoint {
    board: GameBoard,
    at: OffsetDateTime,
    /// How many of the round's mistakes were made by then.
    mistakes: usize,
}

/// The first dealer of a match at a table without a random draw: the seat before North, so North speaks first.
const FIRST_DEALER: usize = 3;

/// The seat before North in a table of `seats` seats: the first dealer of a match without a draw.
fn first_dealer_without_draw(seats: usize) -> usize {
    if seats == 4 { FIRST_DEALER } else { seats - 1 }
}

/// Where the table stands: waiting for its first deal, in the auction, or playing the cards (the auction stays beside
/// the board: the player sees it, and the next dealer comes from it).
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
enum Phase {
    Lobby,
    Auction {
        bidding: BiddingState,
    },
    Play {
        bidding: BiddingState,
        board: GameBoard,
    },
}

/// A match in progress or finished: its score and what belongs to it alone.
#[derive(Debug)]
struct MatchState {
    score: MatchScore,
    id: Uuid,
    /// The playing style of each seat's bot (US-239).
    styles: [Style; 4],
    /// The seed of the styles, which also draws the mistakes of the Relaxed bots (US-240).
    style_seed: Option<i64>,
    /// The seats that asked for a rematch of the finished match (US-114); empty once a new match is dealt.
    rematch_votes: Vec<usize>,
    round_recorded: bool,
    /// What an undo returns to, and how many undos the match has used (US-146).
    undo: Option<UndoPoint>,
    undos_used: u32,
    /// The cards of the finished rounds, for the history (US-276).
    hands: Vec<RoundHand>,
}

impl MatchState {
    fn new(score: MatchScore, id: Uuid, style_seed: Option<i64>) -> Self {
        Self {
            score,
            id,
            styles: style_seed.map_or([Style::Balanced; 4], Style::of_seats),
            style_seed,
            rematch_votes: Vec::new(),
            round_recorded: false,
            undo: None,
            hands: Vec::new(),
            undos_used: 0,
        }
    }
}

/// What a table's task asks of the table: the kinds of change it makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    /// A player's action: a move, a call, the start of a round.
    Act,
    /// A player takes a seat.
    Join,
    /// A seat's stream opened again.
    Reconnect,
    /// A seat's last stream closed.
    Disconnect,
    /// A spectator came or went.
    Watcher,
    /// A deadline fell due: a bot may be made to play.
    Tick,
    /// A deleted account's seats go to bots.
    ReleaseAccount,
}

impl Work {
    /// Whether this kind of change can make a bot play, so search. A disconnection, a reconnection and a spectator only note
    /// a fact: the bots take a seat over at a deadline, which is a [`Tick`](Self::Tick).
    pub const fn can_make_a_bot_play(self) -> bool {
        match self {
            Self::Act | Self::Join | Self::Tick | Self::ReleaseAccount => true,
            Self::Reconnect | Self::Disconnect | Self::Watcher => false,
        }
    }
}

/// The coach's word on the player's turn at a tutorial table (US-199).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coach {
    pub lesson: Option<LessonProgress>,
    /// The card to play.
    pub card: Card,
    pub why: CardReason,
    /// Every other legal card, and why it is not the one.
    pub others: Vec<(Card, WhyNot)>,
}

/// The coach's word on the player's turn to call at a bidding lesson (US-244): the call of the lesson's strategy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallCoach {
    pub lesson: LessonProgress,
    /// The call to make.
    pub call: AuctionDecision,
    pub why: AuctionReason,
    /// Every other legal call, and why it is not the one.
    pub others: Vec<(AuctionDecision, WhyNotCall)>,
}

/// Where the player stands in a lesson: the coached play (from 0) of `steps`, and the lesson (from 1) of `lessons`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonProgress {
    pub id: String,
    pub step: usize,
    pub steps: usize,
    pub number: usize,
    pub lessons: usize,
}

pub struct Table {
    pub id: Uuid,
    pub kind: TableKind,
    pub difficulty: Option<Difficulty>,
    pub invitation_code: Option<String>,
    origin: Origin,
    lobby: Lobby,
    phase: Phase,
    game: Option<MatchState>,
    /// The spectators with an open stream (US-071).
    watching: u32,
    /// The day of the daily deal this table plays (US-150): one round, and its score goes to the day's board.
    daily: Option<time::Date>,
    /// The human in charge of a local device.
    viewer: usize,
    /// Changes with every deal, redeals included.
    auction_id: Uuid,
    auction_deals: u32,
    /// The deals the table has made, redeals within an auction not counted.
    dealt: u32,
    /// The mistakes the Relaxed bots made in this round (US-240).
    round_mistakes: Vec<RecordedMistake>,
    /// The completed-trick count and since when that trick has been shown, at an online table.
    trick_shown: Option<(usize, OffsetDateTime)>,
    version: u64,
    /// While the table is being made, its events belong to version 0, as the table itself does.
    constructing: bool,
    /// The calls and cards played so far, the bots' included (US-163): a change of presence does not count.
    moves: u64,
    last_activity: OffsetDateTime,
    seeds: SeedSource,
    first_dealer: Option<SeedSource>,
    style_seeds: Option<SeedSource>,
    strategy: &'static dyn BotStrategy,
    /// Whether the setup gave the strategy, which then plays every seat whatever its style.
    given_strategy: bool,
    reactions: Reactions,
    /// The seats that went to a bot or came back from it in the last [`HANDOVER_KEPT_FOR`] (US-233).
    handovers: Vec<Handover>,
    /// True while a table is rebuilt from its events: what happened before is not counted again.
    replaying: bool,
    observer: Arc<dyn Observer>,
    pending: Outcome,
    log: Vec<Entry>,
}

impl std::fmt::Debug for Table {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Table")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .field("lobby", &self.lobby)
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

fn conflict(code: &'static str, message: Message) -> Refusal {
    Refusal::conflict(code, message)
}

fn bot_failed(error: GameError) -> Refusal {
    Refusal::Internal(format!("a bot made an illegal move: {error}"))
}

fn auction_error(error: GameError) -> Refusal {
    let message = match error {
        GameError::NotYourTurn => msg::NOT_YOUR_TURN_TO_BID,
        GameError::ContractOnlyInContree => msg::CONTRACT_ONLY_IN_CONTREE,
        GameError::TrumpChoiceOnlyInClassic => msg::TRUMP_CHOICE_ONLY_IN_CLASSIC,
        GameError::AuctionEnded => msg::AUCTION_ENDED,
        GameError::DealerMustChooseTrump => msg::DEALER_MUST_CHOOSE_TRUMP,
        GameError::MustTakeUpturnedSuit => msg::MUST_TAKE_UPTURNED_SUIT,
        GameError::MustChooseAnotherSuit => msg::MUST_CHOOSE_ANOTHER_SUIT,
        GameError::MustChoose => msg::MUST_CHOOSE,
        GameError::InvalidBid => msg::INVALID_BID,
        GameError::BidTooLow => msg::BID_TOO_LOW,
        GameError::CoincheNotAllowed => msg::COINCHE_NOT_ALLOWED,
        GameError::RecontraNotAllowed => msg::RECONTRA_NOT_ALLOWED,
        GameError::BiddingClosed => msg::BIDDING_CLOSED,
        GameError::AllTrumpsNotPlayed => msg::ALL_TRUMPS_NOT_PLAYED,
        GameError::CellFilled => msg::CELL_FILLED,
        GameError::PlayDoesNotFitCell => msg::PLAY_DOES_NOT_FIT_CELL,
        GameError::CoiffeurChoiceOnlyInCoiffeur => msg::COIFFEUR_CHOICE_ONLY_IN_COIFFEUR,
        GameError::PredictionOnlyInDifferenzler => msg::PREDICTION_ONLY_IN_DIFFERENZLER,
        GameError::PredictionTooHigh => msg::PREDICTION_TOO_HIGH,
        other => return board_error(other),
    };
    conflict(error.code(), message)
}

fn board_error(error: GameError) -> Refusal {
    let message = match error {
        GameError::NotYourTurn => msg::NOT_YOUR_TURN_TO_PLAY,
        GameError::IllegalCard => msg::ILLEGAL_CARD,
        GameError::RoundEnded => msg::ROUND_ENDED,
        GameError::NoCompletedTrick => msg::NO_COMPLETED_TRICK,
        other => return auction_error(other),
    };
    conflict(error.code(), message)
}

/// The finished round of a solo table, as the review analysis reads it.
#[derive(Debug, Clone)]
pub struct ReviewInput {
    pub tricks: Vec<Vec<beelot_game::board::SeatCard>>,
    pub trump: beelot_game::Trump,
    pub seat: usize,
    pub variant: beelot_game::Variant,
    pub declarer: usize,
    /// The direction the round was played in (US-225).
    pub direction: beelot_game::Direction,
    /// The mistakes the Relaxed bots made in the round (US-240).
    pub mistakes: Vec<RecordedMistake>,
}

impl ReviewInput {
    /// Why each bot of the round played its cards (US-149).
    pub fn explanations(&self) -> Vec<PlayReason> {
        let bots: Vec<usize> = (0..self.variant.seat_count())
            .filter(|&seat| seat != self.seat)
            .collect();
        play_reasons(&self.tricks, self.trump, self.variant, self.declarer, &bots)
    }
}

/// The view a hint is searched from: taken from the table at once, solved later, so that the search can run anywhere.
#[derive(Debug, Clone)]
pub enum HintInput {
    Card(beelot_game::board::PlayView),
    Bid(beelot_game::bidding::AuctionView),
}

impl HintInput {
    /// The Challenging bot's choice for this view. It searches, so it takes a while.
    pub fn solve(self) -> Hint {
        match self {
            Self::Card(view) => {
                let hint = card_hint(&view);
                Hint::Card {
                    card: CardView::from(hint.card),
                    reason: hint.reason,
                }
            }
            Self::Bid(view) => {
                let hint = auction_hint(&view);
                let action = BidHint::of(hint.decision);
                Hint::Bid {
                    action,
                    reason: hint.reason,
                }
            }
        }
    }
}

impl Table {
    fn new(
        id: Uuid,
        kind: TableKind,
        difficulty: Option<Difficulty>,
        invitation_code: Option<String>,
        lobby: Lobby,
        setup: TableSetup,
        now: OffsetDateTime,
    ) -> Self {
        let strategy = setup.strategy.unwrap_or_else(|| match difficulty {
            Some(difficulty) => strategies::for_difficulty(difficulty),
            None => strategies::for_tables(),
        });
        let viewer = lobby
            .occupied()
            .find(|(_, seat)| seat.kind == SeatKind::Human)
            .map_or(0, |(position, _)| position);
        Self {
            id,
            kind,
            difficulty,
            invitation_code: invitation_code.clone(),
            origin: Origin {
                id,
                kind,
                difficulty,
                invitation_code,
                lobby: lobby.clone(),
                daily: None,
                tutorial: None,
            },
            lobby,
            phase: Phase::Lobby,
            game: None,
            watching: 0,
            daily: None,
            viewer,
            auction_id: Uuid::nil(),
            auction_deals: 0,
            dealt: 0,
            round_mistakes: Vec::new(),
            trick_shown: None,
            version: 0,
            constructing: false,
            moves: 0,
            last_activity: now,
            seeds: setup.seeds,
            first_dealer: setup.first_dealer,
            style_seeds: setup.style_seeds,
            strategy,
            given_strategy: setup.strategy.is_some(),
            reactions: Reactions::new(setup.reactions),
            handovers: Vec::new(),
            replaying: false,
            observer: setup.observer,
            pending: Outcome::default(),
            log: Vec::new(),
        }
    }

    /// A solo or pass-and-play table, dealt at once; its bots play the difficulty's strategy.
    pub fn local(
        id: Uuid,
        difficulty: Difficulty,
        lobby: Lobby,
        setup: TableSetup,
        now: OffsetDateTime,
    ) -> Self {
        let mut table = Self::new(
            id,
            TableKind::Local,
            Some(difficulty),
            None,
            lobby,
            setup,
            now,
        );
        table.constructing = true;
        table
            .begin_match(now)
            .expect("the first deal of a local table");
        table.constructing = false;
        table
    }

    /// A private or public table, waiting for players; its bots play the table strategy.
    pub fn online(
        id: Uuid,
        kind: TableKind,
        invitation_code: Option<String>,
        lobby: Lobby,
        setup: TableSetup,
        now: OffsetDateTime,
    ) -> Self {
        Self::new(id, kind, None, invitation_code, lobby, setup, now)
    }

    /// The table of a day's deal (US-150): a solo table against the Challenging bots, dealt from `seed` with a first
    /// dealer drawn from it, so every player of the day gets the same cards.
    pub fn daily(
        id: Uuid,
        day: time::Date,
        variant: beelot_game::Variant,
        seed: i64,
        style_seed: i64,
        account: Option<Uuid>,
        now: OffsetDateTime,
    ) -> Self {
        let mut seats = super::seats::local_seats(None).expect("the default seats");
        seats[0].account = account;
        let mut table = Self::local(
            id,
            Difficulty::Challenging,
            Lobby::local(seats, variant, true, true, 1_000),
            TableSetup::seeded(seed)
                .with_seeded_first_dealer(seed)
                .with_style_source(Arc::new(move || style_seed)),
            now,
        );
        table.daily = Some(day);
        table.origin.daily = Some(day);
        table
    }

    /// A tutorial table (US-199): a solo table against three bots whose player is coached. A lesson starts in the play
    /// from its fixed deal and its bots play its script; the free game is dealt as any solo game, to the lowest target.
    pub fn tutorial(
        id: Uuid,
        tutorial: Tutorial,
        setup: TableSetup,
        now: OffsetDateTime,
    ) -> Result<Self, Refusal> {
        let mut variant = beelot_game::Variant::Classic;
        let setup = match &tutorial {
            Tutorial::Lesson { id } => {
                let lesson = tutorial::lesson(id).ok_or(Refusal::NotFound)?;
                setup.with_strategy(lesson.bot())
            }
            Tutorial::Bidding { id } => {
                let lesson = tutorial::bidding_lesson(id).ok_or(Refusal::NotFound)?;
                variant = lesson.variant;
                setup.with_strategy(tutorial::bidding_bot())
            }
            Tutorial::Free => setup.with_strategy(strategies::for_difficulty(Difficulty::Relaxed)),
        };
        let seats = super::seats::local_seats(None)?;
        // A bidding lesson ends with its round: the highest target keeps the match from ending first (US-244).
        let targets = beelot_game::match_score::TARGETS;
        let target = if matches!(tutorial, Tutorial::Bidding { .. }) {
            targets[targets.len() - 1]
        } else {
            targets[0]
        };
        let mut table = Self::new(
            id,
            TableKind::Local,
            Some(Difficulty::Relaxed),
            None,
            Lobby::local(seats, variant, false, false, target),
            setup,
            now,
        );
        table.origin.tutorial = Some(tutorial);
        table.constructing = true;
        table.begin_match(now)?;
        table.constructing = false;
        Ok(table)
    }

    /// The lesson this table plays, when it is a lesson's table.
    fn lesson(&self) -> Option<&'static tutorial::Lesson> {
        match self.origin.tutorial.as_ref()? {
            Tutorial::Lesson { id } => tutorial::lesson(id),
            Tutorial::Bidding { .. } | Tutorial::Free => None,
        }
    }

    /// The bidding lesson this table plays, when it is one (US-244).
    fn bidding_lesson(&self) -> Option<&'static tutorial::BiddingLesson> {
        match self.origin.tutorial.as_ref()? {
            Tutorial::Bidding { id } => tutorial::bidding_lesson(id),
            Tutorial::Lesson { .. } | Tutorial::Free => None,
        }
    }

    /// Whether the bots play the player's seat too: a bidding lesson, once the auction is over.
    fn simulating(&self) -> bool {
        self.bidding_lesson().is_some() && matches!(self.phase, Phase::Play { .. })
    }

    /// Whether a bot makes the seat's moves.
    fn bot_plays(&self, seat: usize) -> bool {
        self.lobby.seat(seat).is_some_and(Seat::played_by_bot) || (seat == 0 && self.simulating())
    }

    /// The tutorial this table plays, when it is one.
    pub fn tutorial_kind(&self) -> Option<&Tutorial> {
        self.origin.tutorial.as_ref()
    }

    /// What the coach tells the player on their turn to play a card at a tutorial table: the card, why it is right and
    /// why each other legal card is not. Nothing at other tables, other turns and in the auction.
    pub fn coach(&self) -> Option<Coach> {
        let tutorial = self.origin.tutorial.as_ref()?;
        let board = self.board()?;
        if board.round_result().is_some()
            || board.reviewing_completed_trick()
            || board.active_seat() != 0
        {
            return None;
        }
        let view = board.play_view(0);
        let (card, lesson) = match tutorial {
            Tutorial::Lesson { id } => {
                let lesson = tutorial::lesson(id)?;
                let index = view.tricks.len() * 4 + view.current_trick.len();
                if !lesson.coaches(index) {
                    return None;
                }
                let step = lesson
                    .coached
                    .iter()
                    .position(|&coached| coached == index)?;
                let card = *lesson.script().get(index)?;
                let progress = LessonProgress {
                    id: lesson.id.to_owned(),
                    step,
                    steps: lesson.coached.len(),
                    number: tutorial::lessons()
                        .iter()
                        .position(|other| other.id == lesson.id)?
                        + 1,
                    lessons: tutorial::lessons().len(),
                };
                (card, Some(progress))
            }
            Tutorial::Bidding { .. } => return None,
            Tutorial::Free => (self.strategy.choose_card(&view), None),
        };
        let explained = explain_card(&view, card);
        Some(Coach {
            lesson,
            card,
            why: explained.why,
            others: explained.others,
        })
    }

    /// What the coach tells the player on their turn to call at a bidding lesson: the call, why it is right and why
    /// each other legal call is not. Nothing at other tables and other turns.
    pub fn call_coach(&self) -> Option<CallCoach> {
        let lesson = self.bidding_lesson()?;
        let Phase::Auction { bidding } = &self.phase else {
            return None;
        };
        if bidding.completed_board().is_some() || bidding.active_seat() != 0 {
            return None;
        }
        let view = bidding.auction_view(0);
        let call = tutorial::bidding_bot().decide_auction(&view);
        let explained = explain_call(&view, call);
        let made = view.auction.iter().filter(|call| call.seat == 0).count();
        let lessons = tutorial::bidding_lessons();
        Some(CallCoach {
            lesson: LessonProgress {
                id: lesson.id.to_owned(),
                step: made.min(lesson.calls.len().saturating_sub(1)),
                steps: lesson.calls.len(),
                number: lessons.iter().position(|other| other.id == lesson.id)? + 1,
                lessons: lessons.len(),
            },
            call,
            why: explained.why,
            others: explained.others,
        })
    }

    /// Whether the lesson is over: the trick of a card lesson's last coached card is complete, or the round of a
    /// bidding lesson is scored.
    pub fn lesson_done(&self) -> bool {
        if self.bidding_lesson().is_some() {
            return self
                .board()
                .is_some_and(|board| board.round_result().is_some());
        }
        let Some(Tutorial::Lesson { id }) = self.origin.tutorial.as_ref() else {
            return false;
        };
        let (Some(lesson), Some(board)) = (tutorial::lesson(id), self.board()) else {
            return false;
        };
        let plays = board.completed_tricks() * 4
            + if board.reviewing_completed_trick() {
                0
            } else {
                board.visible_trick().len()
            };
        let last = lesson.coached.last().copied().unwrap_or(0);
        plays >= (last / 4 + 1) * 4
    }

    pub fn lobby(&self) -> &Lobby {
        &self.lobby
    }

    pub fn bidding(&self) -> Option<&BiddingState> {
        match &self.phase {
            Phase::Lobby => None,
            Phase::Auction { bidding } | Phase::Play { bidding, .. } => Some(bidding),
        }
    }

    pub fn board(&self) -> Option<&GameBoard> {
        match &self.phase {
            Phase::Play { board, .. } => Some(board),
            _ => None,
        }
    }

    /// What the table was before its first event; with [`entries`](Self::entries), all it is.
    pub fn origin(&self) -> &Origin {
        &self.origin
    }

    /// The mistakes the Relaxed bots made in the current round (US-240).
    pub fn mistakes(&self) -> &[RecordedMistake] {
        &self.round_mistakes
    }

    /// Every change of the table so far, in order.
    pub fn entries(&self) -> &[Entry] {
        &self.log
    }

    /// Whether the last card of a solo player can still be taken back, and how many undos the match has left.
    /// The server keeps the time: a late request is refused even while the button is shown.
    pub fn undo_offered(&self) -> bool {
        self.game
            .as_ref()
            .is_some_and(|game| game.undo.is_some() && game.undos_used < UNDO_LIMIT)
    }

    pub fn undos_left(&self) -> u32 {
        if self.kind == TableKind::Local && !self.pass_and_play() {
            UNDO_LIMIT.saturating_sub(self.game.as_ref().map_or(0, |game| game.undos_used))
        } else {
            0
        }
    }

    /// The seats that asked for a rematch of the finished match.
    pub fn rematch_voted(&self) -> &[usize] {
        self.game
            .as_ref()
            .map_or(&[], |game| game.rematch_votes.as_slice())
    }

    /// The connected humans who have not asked for a rematch yet; bots and disconnected seats do not hold it up.
    pub fn rematch_pending(&self) -> Vec<usize> {
        self.lobby
            .occupied()
            .filter(|(position, seat)| {
                !seat.played_by_bot()
                    && seat.connection == Connection::Connected
                    && !self.rematch_voted().contains(position)
            })
            .map(|(position, _)| position)
            .collect()
    }

    pub fn match_score(&self) -> Option<&MatchScore> {
        self.game.as_ref().map(|game| &game.score)
    }

    pub fn auction_id(&self) -> Uuid {
        self.auction_id
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    /// How many calls and cards have been played at this table, the bots' included.
    pub fn moves(&self) -> u64 {
        self.moves
    }

    pub fn last_activity(&self) -> OffsetDateTime {
        self.last_activity
    }

    /// The reactions sent at the table in the last 30 seconds, oldest first.
    pub fn reactions(&self, now: OffsetDateTime) -> Vec<Reaction> {
        self.reactions.recent(now)
    }

    /// Every reaction the table still keeps, with its send time: a reader keeps the ones of the last
    /// [`KEPT_FOR`](super::reactions::KEPT_FOR) at its own `now`.
    pub fn kept_reactions(&self) -> Vec<Reaction> {
        self.reactions.kept()
    }

    /// The strategy of the table's difficulty, or the one its setup gave.
    pub fn strategy(&self) -> &'static dyn BotStrategy {
        self.strategy
    }

    /// The strategy that plays the seat's bot: in Classic Belote and Contrée, the difficulty's in the style the seat
    /// has for this match (US-239). Players are never told the style.
    pub fn bot_strategy(&self, seat: usize) -> &'static dyn BotStrategy {
        if self.given_strategy
            || !matches!(self.lobby.variant(), Variant::Classic | Variant::Contree)
        {
            return self.strategy;
        }
        let style = self
            .game
            .as_ref()
            .and_then(|game| game.styles.get(seat).copied())
            .unwrap_or_default();
        strategies::styled(self.difficulty.unwrap_or(Difficulty::Challenging), style)
    }

    /// The draw of a Relaxed bot's move (US-240), when the table's bots make mistakes: its own Relaxed bots, in
    /// Classic Belote and Contrée, in a match with a style seed. `index` counts the seat's moves of the round.
    fn mistake_draw(&self, seat: usize, index: u32) -> Option<Draw> {
        if self.given_strategy
            || self.difficulty != Some(Difficulty::Relaxed)
            || !matches!(self.lobby.variant(), Variant::Classic | Variant::Contree)
        {
            return None;
        }
        let seed = self.game.as_ref()?.style_seed?;
        Some(Draw {
            seed,
            seat,
            round: self.dealt,
            index,
        })
    }

    /// The seat's bot's call, with the mistake it made on purpose, if any.
    fn bot_call(&self, seat: usize, view: &AuctionView) -> (AuctionDecision, Option<Mistake>) {
        let calls = view.auction.iter().filter(|call| call.seat == seat).count();
        match self.mistake_draw(seat, 16 + calls as u32) {
            Some(draw) => {
                strategies::mistaken(self.bot_style(seat)).decide_auction_noted(view, &draw)
            }
            None => (self.bot_strategy(seat).decide_auction(view), None),
        }
    }

    /// The seat's bot's card, with the mistake it made on purpose, if any.
    fn bot_card(&self, seat: usize, view: &PlayView) -> (Card, Option<Mistake>) {
        let played = 8u32.saturating_sub(view.hand.len() as u32);
        match self.mistake_draw(seat, played) {
            Some(draw) => strategies::mistaken(self.bot_style(seat)).choose_card_noted(view, &draw),
            None => (self.bot_strategy(seat).choose_card(view), None),
        }
    }

    /// The playing style the seat's bot has for this match.
    fn bot_style(&self, seat: usize) -> Style {
        self.game
            .as_ref()
            .and_then(|game| game.styles.get(seat).copied())
            .unwrap_or_default()
    }

    /// Whether several humans share the device of a local table.
    pub fn pass_and_play(&self) -> bool {
        self.kind == TableKind::Local
            && self
                .lobby
                .occupied()
                .filter(|(_, seat)| seat.kind == SeatKind::Human)
                .count()
                > 1
    }

    /// Whether a bot that may search sampled deals, which takes a while, may move during the next change: any strategy
    /// but the Relaxed one, which answers at once.
    pub fn needs_blocking_bot(&self) -> bool {
        !std::ptr::addr_eq(
            self.strategy,
            strategies::for_difficulty(Difficulty::Relaxed),
        ) && self.lobby.occupied().any(|(_, seat)| seat.played_by_bot())
    }

    /// Whether `work` can make a bot that searches play at this table: only then is it worth leaving the async threads
    /// for the blocking pool (US-185).
    pub fn may_search_for(&self, work: Work) -> bool {
        work.can_make_a_bot_play() && self.needs_blocking_bot()
    }

    /// The card or the call the Challenging bot would choose for the human whose turn it is (US-065). A hint is a
    /// question: it changes nothing, not even the version. Only local tables give them.
    pub fn hint(&self, actor: Actor) -> Result<Hint, Refusal> {
        self.hint_input(actor).map(HintInput::solve)
    }

    /// What [`hint`](Self::hint) searches from: the view of the human whose turn it is. Cheap; the search is
    /// [`HintInput::solve`].
    pub fn hint_input(&self, actor: Actor) -> Result<HintInput, Refusal> {
        if self.kind != TableKind::Local {
            return Err(Refusal::NotFound);
        }
        let no_hint = || conflict("no-hint", msg::NO_HINT);
        // The hints' search counts four hands: the two-player game gives none (US-219). Nor does Klaverjas, whose
        // trumping rule and roem the search does not know (US-213).
        if !self.lobby.variant().has_hints() {
            return Err(no_hint());
        }
        if let Some(board) = self.board() {
            if board.round_result().is_some() || board.reviewing_completed_trick() {
                return Err(no_hint());
            }
            let seat = self
                .mover(actor, board.active_seat())
                .map_err(|_| no_hint())?;
            let view = board.play_view(seat);
            if view.legal_cards.is_empty() {
                return Err(no_hint());
            }
            return Ok(HintInput::Card(view));
        }
        let bidding = self.bidding().ok_or_else(no_hint)?;
        let seat = self
            .mover(actor, bidding.active_seat())
            .map_err(|_| no_hint())?;
        Ok(HintInput::Bid(bidding.auction_view(seat)))
    }

    /// What an owner needs to invite a friend (US-070): the table and its invitation code. Only the owner of a private
    /// table that is still waiting may invite.
    pub fn invitation(&self, actor: Actor) -> Result<(Uuid, String), Refusal> {
        let refused = || conflict("invite-owner-only", msg::INVITE_OWNER_ONLY);
        let seat = self.seat_of(actor)?;
        if self.kind != TableKind::Private
            || seat != self.lobby.owner()
            || self.lobby.status() != Status::WaitingForPlayers
        {
            return Err(refused());
        }
        let code = self.invitation_code.clone().ok_or_else(refused)?;
        Ok((self.id, code))
    }

    /// What the analysis of the finished round needs (US-067): its tricks, the trump and the one human's seat. Only a
    /// solo table has a single human, and only once the round is over.
    pub fn review_input(&self, actor: Actor) -> Result<ReviewInput, Refusal> {
        let no_review = || conflict("no-review", msg::NO_REVIEW);
        if self.kind != TableKind::Local {
            return Err(Refusal::NotFound);
        }
        self.seat_of(actor)?;
        let board = self.board().ok_or_else(no_review)?;
        let summary = board.round_summary().ok_or_else(no_review)?;
        if !board.variant().has_hints() {
            return Err(no_review());
        }
        let humans: Vec<usize> = (0..4)
            .filter(|&seat| {
                self.lobby
                    .seat(seat)
                    .is_some_and(|held| !held.played_by_bot())
            })
            .collect();
        let [seat] = humans[..] else {
            return Err(no_review());
        };
        Ok(ReviewInput {
            tricks: board
                .review()
                .into_iter()
                .map(|trick| trick.cards)
                .collect(),
            trump: summary.trump,
            seat,
            variant: board.variant(),
            direction: board.direction(),
            declarer: board.declarer(),
            mistakes: self.round_mistakes.clone(),
        })
    }

    /// The finished round as a record that can be shared (US-234): none while the round is not over, nor in a variant
    /// without replays. It holds the cards and nothing about the players.
    pub fn hand_record(&self) -> Option<beelot_game::bot::replay::HandRecord> {
        let board = self.board()?;
        let summary = board.round_summary()?;
        board
            .variant()
            .has_hints()
            .then(|| beelot_game::bot::replay::HandRecord {
                variant: board.variant(),
                trump: summary.trump,
                declarer: board.declarer(),
                direction: board.direction(),
                tricks: board
                    .review()
                    .into_iter()
                    .map(|trick| trick.cards)
                    .collect(),
            })
    }

    /// Why each bot of a finished solo round played its cards (US-149), from the bots' own views. Only the table's one
    /// human may ask, and only once the round is over.
    pub fn explanations(&self, actor: Actor) -> Result<Vec<PlayReason>, Refusal> {
        Ok(self.review_input(actor)?.explanations())
    }

    /// Marks the table as used now, so it isn't evicted as idle.
    pub fn touch(&mut self, now: OffsetDateTime) {
        self.last_activity = now;
    }

    /// How many spectators are watching now.
    pub fn watching(&self) -> u32 {
        self.watching
    }

    /// A spectator's stream opened or closed: the players see the new count.
    pub fn watcher_changed(&mut self, joined: bool) {
        let at = self.last_activity;
        self.emit(at, Event::WatcherChanged { joined })
            .expect("a watcher always changes the count");
        self.version += 1;
    }

    fn changed(&mut self) -> Outcome {
        self.version += 1;
        std::mem::take(&mut self.pending)
    }

    /// Applies a player's action. Every accepted change is a new version; a refusal or a no-op changes nothing.
    pub fn apply(
        &mut self,
        actor: Actor,
        action: Action,
        now: OffsetDateTime,
    ) -> Result<Outcome, Refusal> {
        if actor == Actor::Spectator {
            return Err(conflict("spectator", msg::SPECTATOR_READ_ONLY));
        }
        let changed = self.dispatch(actor, action, now)?;
        self.last_activity = now;
        if !changed {
            return Ok(Outcome::default());
        }
        Ok(self.changed())
    }

    /// Rebuilds a table from its origin and its entries. No bot plays and nothing is drawn: every deal, call and card
    /// is in the events, so `setup` only gives the table what it needs to go on afterwards.
    pub fn replay(origin: &Origin, setup: TableSetup, entries: &[Entry]) -> Result<Self, Refusal> {
        let at = entries
            .first()
            .map_or(OffsetDateTime::UNIX_EPOCH, |entry| entry.at);
        let mut table = Self::new(
            origin.id,
            origin.kind,
            origin.difficulty,
            origin.invitation_code.clone(),
            origin.lobby.clone(),
            setup,
            at,
        );
        table.daily = origin.daily;
        table.origin.daily = origin.daily;
        table.origin.tutorial = origin.tutorial.clone();
        table.replaying = true;
        for entry in entries {
            table.apply_event(entry.at, &entry.event)?;
            table.log.push(entry.clone());
            table.version = entry.version;
            table.last_activity = entry.at;
        }
        table.replaying = false;
        table.pending = Outcome::default();
        Ok(table)
    }

    /// Applies the event and, once it was accepted, keeps it. A refused event changes nothing and is not kept.
    fn emit(&mut self, at: OffsetDateTime, event: Event) -> Result<(), Refusal> {
        self.apply_event(at, &event)?;
        let version = if self.constructing {
            self.version
        } else {
            self.version + 1
        };
        self.log.push(Entry { version, at, event });
        Ok(())
    }

    /// The only code that changes the table. It is deterministic: it never asks a bot, never draws a number and
    /// reads no clock, only `at`.
    fn apply_event(&mut self, at: OffsetDateTime, event: &Event) -> Result<(), Refusal> {
        match event {
            Event::Joined { name, account } => {
                self.lobby.join(name.clone(), *account)?;
            }
            Event::Left { seat } => {
                if self.kind == TableKind::Local {
                    self.pending.removed = true;
                } else {
                    self.lobby.leave(*seat)?;
                    self.pending.removed = self.lobby.is_empty();
                }
                self.forfeit_undo();
            }
            Event::SeatChosen { seat, to } => {
                self.lobby.choose_seat(*seat, *to)?;
            }
            Event::ReadySet { seat, ready } => self.lobby.set_ready(*seat, *ready)?,
            Event::Started {
                seat,
                fill_with_bots,
            } => {
                if *fill_with_bots {
                    self.lobby.start_with_bots(*seat)?;
                } else {
                    self.lobby.start(*seat)?;
                }
            }
            Event::BotsFilled => {
                if !self.lobby.fill_with_bots_if_due(at) {
                    return Err(Refusal::Internal("the bots were not due".into()));
                }
            }
            Event::SettingsChanged {
                seat,
                announcements,
                all_trumps,
                klaverjas_rules,
                pilotta_rules,
                schieber_rules,
                differenzler_players,
                classic_rules,
                turn_timer,
                target,
            } => {
                // Every setting is checked before any changes.
                let mut lobby = self.lobby.clone();
                if let Some(on) = announcements {
                    lobby.set_announcements(*seat, *on)?;
                }
                if let Some(on) = all_trumps {
                    lobby.set_all_trumps(*seat, *on)?;
                }
                if let Some(rules) = klaverjas_rules {
                    lobby.set_klaverjas_rules(*seat, *rules)?;
                }
                if let Some(rules) = pilotta_rules {
                    lobby.set_pilotta_rules(*seat, *rules)?;
                }
                if let Some(rules) = schieber_rules {
                    lobby.set_schieber_rules(*seat, *rules)?;
                }
                if let Some(players) = differenzler_players {
                    lobby.set_differenzler_players(*seat, *players)?;
                }
                if let Some(rules) = classic_rules {
                    lobby.set_classic_rules(*seat, *rules)?;
                }
                if let Some(seconds) = turn_timer {
                    lobby.set_turn_timer(*seat, *seconds)?;
                }
                if let Some(target) = target {
                    lobby.set_target(*seat, *target)?;
                }
                self.lobby = lobby;
            }
            Event::AvatarSet { seat, avatar } => self.lobby.set_avatar(*seat, avatar.as_deref())?,
            Event::SpectatorsSet { seat, allowed } => self.lobby.set_spectators(*seat, *allowed)?,
            Event::Disconnected { seat } => self.lobby.disconnect(*seat, at)?,
            Event::Reconnected { seat } => self.lobby.reconnect(*seat)?,
            Event::BotsTookOver { timeout_ms } => {
                let taken = self
                    .lobby
                    .replace_expired_disconnections(at, Duration::from_millis(*timeout_ms));
                self.note_handovers(&taken, true, at);
            }
            Event::AccountReleased { account } => self.release_seats(*account)?,
            Event::WatcherChanged { joined } => {
                self.watching = if *joined {
                    self.watching + 1
                } else {
                    self.watching.saturating_sub(1)
                };
            }
            Event::MatchBegan {
                match_id,
                style_seed,
            } => {
                self.game = Some(MatchState::new(
                    self.new_match_score(),
                    *match_id,
                    *style_seed,
                ));
                self.observer.match_started(self.kind);
            }
            Event::Rematched {
                match_id,
                style_seed,
            } => {
                self.game = Some(MatchState::new(
                    self.new_match_score(),
                    *match_id,
                    *style_seed,
                ));
            }
            Event::Dealt {
                dealer,
                seed,
                from_pile,
            } => {
                self.deal(*dealer, *seed, *from_pile);
                self.give_seats_back(at);
            }
            Event::Called {
                seat,
                decision,
                by_bot,
                mistake,
            } => {
                let Phase::Auction { bidding } = &mut self.phase else {
                    return Err(auction_error(GameError::AuctionEnded));
                };
                bidding.apply(*seat, *decision).map_err(|error| {
                    if *by_bot {
                        bot_failed(error)
                    } else {
                        auction_error(error)
                    }
                })?;
                let deals = bidding.deals();
                let board = bidding.completed_board().cloned();
                self.moves += 1;
                self.forfeit_undo();
                if let Some(mistake) = *mistake {
                    self.round_mistakes.push(RecordedMistake {
                        mistake,
                        seat: *seat,
                        step: MistakeStep::Bid,
                    });
                }
                if deals != self.auction_deals {
                    self.auction_deals = deals;
                    self.auction_id = deal_id(self.id, self.dealt, deals);
                }
                if let Some(board) = board {
                    let Phase::Auction { bidding } =
                        std::mem::replace(&mut self.phase, Phase::Lobby)
                    else {
                        unreachable!("the phase was the auction");
                    };
                    self.phase = Phase::Play { bidding, board };
                }
            }
            Event::CardPlayed {
                seat,
                card,
                declare,
                by_bot,
                mistake,
            } => {
                let local_solo = self.kind == TableKind::Local && !self.pass_and_play();
                let Phase::Play { board, .. } = &mut self.phase else {
                    return Err(conflict("auction-not-finished", msg::AUCTION_NOT_FINISHED));
                };
                let before = board.clone();
                let place = mistake.map(|_| {
                    let view = board.play_view(*seat);
                    (view.tricks.len(), view.current_trick.len())
                });
                let mistakes_before = self.round_mistakes.len();
                board.play(*seat, *card, *declare).map_err(|error| {
                    if *by_bot {
                        bot_failed(error)
                    } else {
                        board_error(error)
                    }
                })?;
                self.moves += 1;
                if let (Some(mistake), Some((trick, position))) = (*mistake, place) {
                    self.round_mistakes.push(RecordedMistake {
                        mistake,
                        seat: *seat,
                        step: MistakeStep::Card { trick, position },
                    });
                }
                // A card that ends the round is final: the score is already counted.
                let round_over = board.round_result().is_some();
                if let Some(game) = self.game.as_mut() {
                    if round_over {
                        game.undo = None;
                    } else if !*by_bot {
                        game.undo = local_solo.then_some(UndoPoint {
                            board: before,
                            at,
                            mistakes: mistakes_before,
                        });
                    }
                }
                self.stamp_trick_review(at);
                self.record_round_if_complete(at);
            }
            Event::TrickCollected => {
                let Phase::Play { board, .. } = &mut self.phase else {
                    return Err(conflict("auction-not-finished", msg::AUCTION_NOT_FINISHED));
                };
                board.continue_after_trick().map_err(board_error)?;
                self.forfeit_undo();
                self.stamp_trick_review(at);
                self.record_round_if_complete(at);
                self.give_seats_back(at);
            }
            // The board played these cards when the trick before was collected: nothing more to do.
            Event::LastTrickPlayed { .. } => {}
            Event::CardTakenBack => {
                let point = self
                    .game
                    .as_mut()
                    .and_then(|game| game.undo.take())
                    .ok_or_else(|| conflict("undo-unavailable", msg::UNDO_UNAVAILABLE))?;
                let Phase::Play { board, .. } = &mut self.phase else {
                    return Err(conflict("undo-unavailable", msg::UNDO_UNAVAILABLE));
                };
                *board = point.board;
                self.round_mistakes.truncate(point.mistakes);
                if let Some(game) = self.game.as_mut() {
                    game.undos_used += 1;
                }
                self.trick_shown = None;
            }
            Event::RematchAsked { seat } => {
                if let Some(game) = self.game.as_mut() {
                    game.rematch_votes.push(*seat);
                }
            }
            Event::Reacted {
                seat,
                reaction,
                sequence,
            } => self.reactions.insert(*seat, *reaction, at, *sequence),
        }
        self.refresh_viewer();
        Ok(())
    }

    /// Notes seats that went to a bot or came back, to announce them.
    fn note_handovers(&mut self, positions: &[usize], to_bot: bool, at: OffsetDateTime) {
        self.handovers
            .retain(|handover| handover.at > at - HANDOVER_KEPT_FOR);
        self.handovers
            .extend(positions.iter().map(|&position| Handover {
                position,
                to_bot,
                at,
            }));
    }

    /// At a trick or a deal, a player who came back gets the seat the bot played (US-233).
    fn give_seats_back(&mut self, at: OffsetDateTime) {
        let back = self.lobby.take_back_seats();
        if !back.is_empty() {
            self.note_handovers(&back, false, at);
            if !self.replaying {
                for _ in &back {
                    self.observer.seat_taken_back(self.kind);
                }
            }
        }
    }

    /// Every handover the table still keeps: a reader keeps the ones of the last [`HANDOVER_KEPT_FOR`] at its own `now`.
    pub fn kept_handovers(&self) -> Vec<Handover> {
        self.handovers.clone()
    }

    /// The handovers announced at `now`, oldest first (US-233).
    pub fn handovers(&self, now: OffsetDateTime) -> Vec<Handover> {
        self.handovers
            .iter()
            .filter(|handover| handover.at > now - HANDOVER_KEPT_FOR)
            .copied()
            .collect()
    }

    /// Anything but a card makes the last card final (US-146).
    fn forfeit_undo(&mut self) {
        if let Some(game) = self.game.as_mut() {
            game.undo = None;
        }
    }

    /// Deals a new auction: shuffled from `seed`, or from the last round's tricks. Every deal of the table keeps its
    /// variant and its options.
    fn deal(&mut self, dealer: usize, seed: i64, from_pile: bool) {
        self.round_mistakes.clear();
        if let Some(lesson) = self.bidding_lesson() {
            let bidding = lesson
                .bidding()
                .with_announcements(self.lobby.announcements())
                .with_all_trumps(self.lobby.all_trumps());
            self.auction_deals = bidding.deals();
            self.dealt += 1;
            self.auction_id = deal_id(self.id, self.dealt, self.auction_deals);
            self.phase = Phase::Auction { bidding };
            if let Some(game) = self.game.as_mut() {
                game.round_recorded = false;
                game.rematch_votes.clear();
                game.undo = None;
            }
            self.trick_shown = None;
            return;
        }
        if let Some(lesson) = self.lesson() {
            let bidding = lesson.bidding();
            let board = bidding
                .completed_board()
                .cloned()
                .expect("a lesson's deal is ready to play");
            self.auction_deals = bidding.deals();
            self.dealt += 1;
            self.auction_id = deal_id(self.id, self.dealt, self.auction_deals);
            self.phase = Phase::Play { bidding, board };
            if let Some(game) = self.game.as_mut() {
                game.round_recorded = false;
                game.rematch_votes.clear();
                game.undo = None;
            }
            self.trick_shown = None;
            return;
        }
        let deck = if from_pile {
            self.board().and_then(|board| board.gathered_deck(dealer))
        } else {
            None
        };
        let rng = Box::new(SplitMix64::new(seed));
        let bidding = if self.lobby.variant() == Variant::Differenzler {
            BiddingState::differenzler(dealer, rng, deck, self.lobby.differenzler_players())
        } else {
            BiddingState::dealt_from_with_rules(
                self.lobby.variant(),
                dealer,
                rng,
                deck,
                self.lobby.classic_rules(),
            )
            .with_announcements(self.lobby.announcements())
            .with_all_trumps(self.lobby.all_trumps())
            .with_klaverjas_rules(self.lobby.klaverjas_rules())
            .with_pilotta_rules(self.lobby.pilotta_rules())
            .with_schieber_rules(self.lobby.schieber_rules())
            .with_coiffeur_slate(
                self.game
                    .as_ref()
                    .and_then(|game| game.score.coiffeur_slate())
                    .unwrap_or_default(),
            )
        };
        self.auction_deals = bidding.deals();
        self.dealt += 1;
        self.auction_id = deal_id(self.id, self.dealt, self.auction_deals);
        self.phase = Phase::Auction { bidding };
        if let Some(game) = self.game.as_mut() {
            game.round_recorded = false;
            game.rematch_votes.clear();
            game.undo = None;
        }
        self.trick_shown = None;
    }

    /// Takes a deleted account away from the table: it leaves a table still waiting for players, and a bot plays its
    /// seat, as "Deleted player", in a match.
    fn release_seats(&mut self, account: Uuid) -> Result<(), Refusal> {
        let seats: Vec<usize> = self
            .lobby
            .occupied()
            .filter(|(_, seat)| seat.account == Some(account))
            .map(|(position, _)| position)
            .collect();
        for position in seats {
            if self.lobby.status() == Status::WaitingForPlayers {
                self.lobby.leave(position)?;
            } else {
                let seat = self.lobby.seat_mut(position).ok_or(Refusal::NotSeated)?;
                seat.account = None;
                if self.kind != TableKind::Local {
                    self.lobby.hand_to_bot(position, DELETED_PLAYER)?;
                }
            }
        }
        self.pending.removed = self.lobby.is_empty();
        Ok(())
    }

    fn seat_of(&self, actor: Actor) -> Result<usize, Refusal> {
        match (actor, self.kind) {
            (Actor::Seat(position), TableKind::Private | TableKind::Public) => Ok(position),
            (Actor::Device, TableKind::Local) => Ok(self.viewer),
            _ => Err(Refusal::NotSeated),
        }
    }

    /// The seat that makes a move: an online player's own, or the human whose turn it is on a local device.
    fn mover(&self, actor: Actor, active: usize) -> Result<usize, Refusal> {
        match actor {
            Actor::Device => {
                self.seat_of(actor)?;
                match self.lobby.seat(active) {
                    Some(seat) if !seat.played_by_bot() => Ok(active),
                    _ => Err(conflict("not-your-turn", msg::NOT_YOUR_TURN)),
                }
            }
            Actor::Seat(_) | Actor::Spectator => self.seat_of(actor),
        }
    }

    fn dispatch(
        &mut self,
        actor: Actor,
        action: Action,
        now: OffsetDateTime,
    ) -> Result<bool, Refusal> {
        match action {
            Action::Ready { ready } => {
                let seat = self.seat_of(actor)?;
                self.emit(now, Event::ReadySet { seat, ready })?;
            }
            Action::Seat { position } => {
                let seat = self.seat_of(actor)?;
                self.emit(now, Event::SeatChosen { seat, to: position })?;
            }
            Action::Start { fill_with_bots } => {
                let seat = self.seat_of(actor)?;
                self.emit(
                    now,
                    Event::Started {
                        seat,
                        fill_with_bots,
                    },
                )?;
                self.begin_match(now)?;
            }
            Action::Settings {
                announcements,
                all_trumps,
                klaverjas_rules,
                pilotta_rules,
                schieber_rules,
                differenzler_players,
                classic_rules,
                turn_timer,
                target,
            } => {
                let seat = self.seat_of(actor)?;
                if announcements.is_none()
                    && all_trumps.is_none()
                    && klaverjas_rules.is_none()
                    && pilotta_rules.is_none()
                    && schieber_rules.is_none()
                    && differenzler_players.is_none()
                    && classic_rules.is_none()
                    && turn_timer.is_none()
                    && target.is_none()
                {
                    return Ok(false);
                }
                self.emit(
                    now,
                    Event::SettingsChanged {
                        seat,
                        announcements,
                        all_trumps,
                        klaverjas_rules,
                        pilotta_rules,
                        schieber_rules,
                        differenzler_players,
                        classic_rules,
                        turn_timer,
                        target,
                    },
                )?;
            }
            Action::Avatar { avatar } => {
                let seat = self.seat_of(actor)?;
                if self.lobby.seat(seat).is_some_and(|s| s.avatar == avatar) {
                    return Ok(false);
                }
                self.emit(now, Event::AvatarSet { seat, avatar })?;
            }
            Action::Spectators { allowed } => {
                let seat = self.seat_of(actor)?;
                self.emit(now, Event::SpectatorsSet { seat, allowed })?;
            }
            Action::Pass => self.auction(actor, now, AuctionDecision::Pass)?,
            Action::Trump { suit } => self.auction(actor, now, AuctionDecision::Trump { suit })?,
            Action::Contract { value, suit } => {
                let trump = suit.ok_or_else(|| conflict("suit-required", msg::SUIT_REQUIRED))?;
                self.auction(actor, now, AuctionDecision::Bid { value, trump })?
            }
            Action::Coinche => self.auction(actor, now, AuctionDecision::Coinche)?,
            Action::Predict { points } => {
                self.auction(actor, now, AuctionDecision::Predict { points })?
            }
            Action::Recontra => self.auction(actor, now, AuctionDecision::Recontra)?,
            Action::Schieben => {
                if !self.lobby.variant().chooses_by_push() {
                    return Err(conflict(
                        "schieben-only-in-schieber",
                        msg::SCHIEBEN_ONLY_IN_SCHIEBER,
                    ));
                }
                self.auction(actor, now, AuctionDecision::Pass)?
            }
            Action::Choose { trump } => {
                self.auction(actor, now, AuctionDecision::Choose { trump })?
            }
            Action::ChooseCoiffeur { choice } => {
                self.auction(actor, now, AuctionDecision::ChooseCoiffeur { choice })?
            }
            Action::Card {
                rank,
                suit,
                declare,
            } => {
                let board = self.started_board()?;
                let seat = self.mover(actor, board.active_seat())?;
                let rank = Rank::JASS
                    .into_iter()
                    .find(|candidate| candidate.label() == rank)
                    .ok_or_else(|| board_error(GameError::IllegalCard))?;
                let played = Card::new(rank, suit);
                if let Some(coach) = self.coach() {
                    let legal = board.legal_cards(seat).contains(&played);
                    if legal && played != coach.card {
                        return Err(conflict("tutorial-card", msg::TUTORIAL_CARD));
                    }
                }
                self.emit(
                    now,
                    Event::CardPlayed {
                        seat,
                        card: played,
                        declare: declare.unwrap_or(false),
                        by_bot: false,
                        mistake: None,
                    },
                )?;
                self.drive_bots(now)?;
            }
            Action::Undo => {
                self.seat_of(actor)?;
                if self.kind != TableKind::Local || self.pass_and_play() {
                    return Err(conflict("undo-unavailable", msg::UNDO_UNAVAILABLE));
                }
                let game = self.game.as_ref();
                let Some(point) = game.and_then(|game| game.undo.as_ref()) else {
                    return Err(conflict("undo-unavailable", msg::UNDO_UNAVAILABLE));
                };
                if game.is_some_and(|game| game.undos_used >= UNDO_LIMIT) {
                    return Err(conflict("undo-limit", msg::UNDO_LIMIT_REACHED));
                }
                if now - point.at > UNDO_WINDOW {
                    return Err(conflict("undo-too-late", msg::UNDO_TOO_LATE));
                }
                self.emit(now, Event::CardTakenBack)?;
            }
            Action::ContinueTrick => {
                self.seat_of(actor)?;
                self.started_board()?;
                self.collect_trick_event(now)?;
                self.drive_bots(now)?;
            }
            Action::NextRound => {
                self.seat_of(actor)?;
                if self.daily.is_some() {
                    return Err(conflict("daily-over", msg::DAILY_OVER));
                }
                let score = self
                    .match_score()
                    .ok_or_else(|| conflict("not-started", msg::NOT_STARTED))?;
                // A bidding lesson ends with its round: the next lesson is another table (US-244).
                if score.complete() || (self.bidding_lesson().is_some() && self.lesson_done()) {
                    return Err(conflict("match-ended", msg::MATCH_ENDED));
                }
                return self.deal_next_round(now, true);
            }
            Action::Rematch => {
                let seat = self.seat_of(actor)?;
                let score = self
                    .match_score()
                    .ok_or_else(|| conflict("not-started", msg::NOT_STARTED))?;
                if !score.complete() {
                    return Ok(false);
                }
                // Online, a rematch is proposed to the table: it starts once every connected human has asked for it.
                if self.kind != TableKind::Local {
                    if self.rematch_voted().contains(&seat) {
                        return Ok(false);
                    }
                    self.emit(now, Event::RematchAsked { seat })?;
                    if !self.rematch_pending().is_empty() {
                        return Ok(true);
                    }
                }
                self.emit(
                    now,
                    Event::Rematched {
                        match_id: Uuid::new_v4(),
                        style_seed: self.draw_style_seed(),
                    },
                )?;
                self.deal_next_round(now, false)?;
            }
            Action::React { reaction } => {
                let seat = self.seat_of(actor)?;
                if self.kind == TableKind::Local || self.lobby.status() != Status::InProgress {
                    return Err(conflict("reactions-closed", msg::REACTIONS_CLOSED));
                }
                self.reactions.check(seat, now)?;
                let sequence = self.reactions.next_sequence();
                self.emit(
                    now,
                    Event::Reacted {
                        seat,
                        reaction,
                        sequence,
                    },
                )?;
            }
            Action::Leave => {
                let seat = self.seat_of(actor)?;
                self.emit(now, Event::Left { seat })?;
            }
        }
        Ok(true)
    }

    /// A call in the auction, from the seat that makes it; the bots then take their turns.
    fn auction(
        &mut self,
        actor: Actor,
        now: OffsetDateTime,
        decision: AuctionDecision,
    ) -> Result<(), Refusal> {
        let active = match &self.phase {
            Phase::Lobby => return Err(conflict("not-started", msg::NOT_STARTED)),
            Phase::Play { .. } => return Err(auction_error(GameError::AuctionEnded)),
            Phase::Auction { bidding } => bidding.active_seat(),
        };
        let seat = self.mover(actor, active)?;
        if let Some(coach) = self.call_coach() {
            let legal = self.bidding().is_some_and(|bidding| {
                legal_calls(&bidding.auction_view(seat)).contains(&decision)
            });
            if legal && decision != coach.call {
                return Err(conflict("tutorial-call", msg::TUTORIAL_CALL));
            }
        }
        self.emit(
            now,
            Event::Called {
                seat,
                decision,
                by_bot: false,
                mistake: None,
            },
        )?;
        self.drive_bots(now)
    }

    fn started_board(&self) -> Result<&GameBoard, Refusal> {
        match &self.phase {
            Phase::Lobby => Err(conflict("not-started", msg::NOT_STARTED)),
            Phase::Auction { .. } => {
                Err(conflict("auction-not-finished", msg::AUCTION_NOT_FINISHED))
            }
            Phase::Play { board, .. } => Ok(board),
        }
    }

    /// A match to the table's target: the next round and a rematch keep it.
    fn new_match_score(&self) -> MatchScore {
        if self.lobby.variant() == Variant::Coiffeur {
            return MatchScore::coiffeur();
        }
        if self.lobby.variant() == Variant::Differenzler {
            return MatchScore::differenzler(self.lobby.differenzler_players());
        }
        MatchScore::to(self.lobby.target()).expect("the lobby holds a valid target")
    }

    fn draw_style_seed(&self) -> Option<i64> {
        self.style_seeds.as_ref().map(|draw| draw())
    }

    fn begin_match(&mut self, now: OffsetDateTime) -> Result<(), Refusal> {
        self.emit(
            now,
            Event::MatchBegan {
                match_id: Uuid::new_v4(),
                style_seed: self.draw_style_seed(),
            },
        )?;
        // Anyone can open a match: the first dealer is drawn, the seat to their left speaks first (US-139).
        let seats = self.lobby.seat_count();
        let direction = self.lobby.classic_rules().direction;
        let dealer = self
            .first_dealer
            .as_ref()
            .map_or(direction.prev(0, seats), |draw| {
                let seats_drawn = i32::try_from(seats).unwrap_or(4);
                usize::try_from(SplitMix64::new(draw()).next_int(seats_drawn))
                    .unwrap_or(first_dealer_without_draw(seats))
                    % seats
            });
        let seed = (self.seeds)();
        self.emit(
            now,
            Event::Dealt {
                dealer,
                seed,
                from_pile: false,
            },
        )?;
        self.drive_bots(now)
    }

    /// Deals the next round once the current one is finished. Within a match, its cards are gathered without a
    /// shuffle (US-085); a rematch starts from a shuffled deck. Several players may click at once, so a call made
    /// after the new deal has already happened is a no-op.
    fn deal_next_round(&mut self, now: OffsetDateTime, same_match: bool) -> Result<bool, Refusal> {
        let Some(board) = self.board() else {
            return Ok(false);
        };
        if board.round_result().is_none() {
            return Err(conflict("round-not-finished", msg::ROUND_NOT_FINISHED));
        }
        let seats = self.lobby.seat_count();
        let previous = self
            .bidding()
            .map_or(first_dealer_without_draw(seats), BiddingState::dealer);
        // The deal passes to the next player in play order (US-225: the dealer's right when the
        // table plays counter-clockwise).
        let dealer = self.lobby.classic_rules().direction.next(previous, seats);
        let seed = (self.seeds)();
        self.emit(
            now,
            Event::Dealt {
                dealer,
                seed,
                from_pile: same_match,
            },
        )?;
        self.drive_bots(now)?;
        Ok(true)
    }

    /// Bots take their turns until a human's turn, a completed trick or the end of the round; each call and card is
    /// an event, and a finished round is added to the match score once.
    fn drive_bots(&mut self, now: OffsetDateTime) -> Result<(), Refusal> {
        while let Phase::Auction { bidding } = &self.phase {
            let seat = bidding.active_seat();
            if bidding.completed_board().is_some() || !self.bot_plays(seat) {
                break;
            }
            let (decision, mistake) = self.bot_call(seat, &bidding.auction_view(seat));
            self.emit(
                now,
                Event::Called {
                    seat,
                    decision,
                    by_bot: true,
                    mistake,
                },
            )?;
        }
        while let Phase::Play { board, .. } = &self.phase {
            let seat = board.active_seat();
            if board.round_result().is_none()
                && board.reviewing_completed_trick()
                && self.simulating()
            {
                // The bots play a bidding lesson's round without waiting for anyone to look at each trick.
                self.collect_trick_event(now)?;
                continue;
            }
            if board.round_result().is_some()
                || board.reviewing_completed_trick()
                || !self.bot_plays(seat)
            {
                break;
            }
            let view = board.play_view(seat);
            if view.legal_cards.is_empty() {
                return Err(bot_failed(GameError::IllegalCard));
            }
            let (card, mistake) = self.bot_card(seat, &view);
            // Bots always declare their announcements (US-060).
            self.emit(
                now,
                Event::CardPlayed {
                    seat,
                    card,
                    declare: true,
                    by_bot: true,
                    mistake,
                },
            )?;
        }
        Ok(())
    }

    /// Collects the trick on show. On the last trick the board plays the round's last cards for the seats, which the
    /// log records right after the collection.
    fn collect_trick_event(&mut self, now: OffsetDateTime) -> Result<(), Refusal> {
        let plays = self
            .board()
            .map(|board| board.last_trick_plays())
            .unwrap_or_default();
        self.emit(now, Event::TrickCollected)?;
        if !plays.is_empty() {
            self.emit(now, Event::LastTrickPlayed { plays })?;
        }
        Ok(())
    }

    fn stamp_trick_review(&mut self, now: OffsetDateTime) {
        let shown = self.board().filter(|board| {
            self.kind != TableKind::Local
                && board.reviewing_completed_trick()
                && board.round_result().is_none()
        });
        self.trick_shown = match (shown, self.trick_shown) {
            (Some(board), Some((count, since))) if count == board.completed_tricks() => {
                Some((count, since))
            }
            (Some(board), _) => Some((board.completed_tricks(), now)),
            (None, _) => None,
        };
    }

    /// Adds a finished round to the match score once, and hands the match over when it ends. Pass-and-play matches
    /// are never handed over: their players cannot be told apart.
    fn record_round_if_complete(&mut self, now: OffsetDateTime) {
        let pass_and_play = self.pass_and_play();
        let account = self.lobby.seat(0).and_then(|seat| seat.account);
        let Phase::Play { board, .. } = &self.phase else {
            return;
        };
        let Some(game) = self.game.as_mut() else {
            return;
        };
        if game.round_recorded {
            return;
        }
        let Some(round) = board.round_summary() else {
            return;
        };
        game.round_recorded = true;
        let tricks: Vec<ReplayedTrick> = board
            .review()
            .into_iter()
            .map(|trick| ReplayedTrick {
                cards: trick.cards,
                winner: trick.winner,
            })
            .collect();
        let modes = round.coiffeur.map_or_else(Vec::new, |choice| {
            (0..tricks.len())
                .map(|trick| choice.play.mode(trick))
                .collect()
        });
        game.hands.push(RoundHand {
            modes,
            trump: round.trump,
            declarer: board.declarer(),
            direction: board.direction(),
            tricks,
        });
        let points = round.result.north_south_awarded;
        let complete = game.score.record_summary(round);
        if let (Some(day), Some(account)) = (self.daily, account) {
            self.pending.daily = Some(DailyResult {
                day,
                account,
                score: points,
            });
        }
        if complete && !pass_and_play && self.origin.tutorial.is_none() {
            self.observer.match_completed(self.kind);
            self.pending.finished = Some(self.finished_match(now));
        }
    }

    fn finished_match(&self, now: OffsetDateTime) -> FinishedMatch {
        let game = self.game.as_ref().expect("a match was played");
        let score = &game.score;
        FinishedMatch {
            id: game.id,
            ended_at: now,
            mode: match self.kind {
                TableKind::Local => Mode::Solo,
                TableKind::Private => Mode::Private,
                TableKind::Public => Mode::Public,
            },
            variant: self.lobby.variant(),
            difficulty: self.difficulty,
            north_south_score: score.north_south(),
            east_west_score: score.east_west(),
            winning_team: score.winner(),
            standings: score.standings().unwrap_or_default(),
            seats: self
                .lobby
                .occupied()
                .map(|(_, seat)| FinishedSeat {
                    account: seat.account,
                    name: seat.name.clone(),
                    bot: seat.played_by_bot(),
                })
                .collect(),
            rounds: score.rounds().to_vec(),
            hands: game.hands.clone(),
            announcements: self.lobby.announcements(),
            all_trumps: self.lobby.all_trumps(),
            target: score.target(),
            undos: game.undos_used,
        }
    }

    /// The human in charge of a local device: the active player when that is a human and no completed trick is on
    /// the table, otherwise the human who was in charge before.
    pub fn viewer(&self) -> usize {
        let active = match (self.board(), self.bidding()) {
            (Some(board), _) => board.active_seat(),
            (None, Some(bidding)) => bidding.active_seat(),
            (None, None) => return self.viewer,
        };
        let trick_shown = self.board().is_some_and(|board| {
            board.round_result().is_some() || board.reviewing_completed_trick()
        });
        let human = self
            .lobby
            .seat(active)
            .is_some_and(|seat| seat.kind == SeatKind::Human);
        if human && !trick_shown {
            active
        } else {
            self.viewer
        }
    }

    fn refresh_viewer(&mut self) {
        self.viewer = self.viewer();
    }

    /// Seats a player at an online table; the fourth player at a public table starts the match.
    pub fn join(
        &mut self,
        name: String,
        account: Option<Uuid>,
        now: OffsetDateTime,
    ) -> Result<usize, Refusal> {
        let position = self.lobby.clone().join(name.clone(), account)?;
        self.emit(now, Event::Joined { name, account })?;
        self.last_activity = now;
        if self.lobby.status() == Status::InProgress {
            self.begin_match(now)?;
        }
        self.changed();
        Ok(position)
    }

    /// Starts a waiting public table with bots once its deadline has passed; true when it did.
    pub fn fill_with_bots_if_due(&mut self, now: OffsetDateTime) -> bool {
        if !self.lobby.clone().fill_with_bots_if_due(now) {
            return false;
        }
        if let Err(error) = self.emit(now, Event::BotsFilled) {
            tracing::warn!(table = %self.id, %error, "the bots could not take the seats");
            return false;
        }
        if let Err(error) = self.begin_match(now) {
            tracing::warn!(table = %self.id, %error, "the bots could not begin the match");
        }
        self.changed();
        true
    }

    pub fn disconnect(&mut self, position: usize, now: OffsetDateTime) -> Result<(), Refusal> {
        self.emit(now, Event::Disconnected { seat: position })?;
        self.changed();
        Ok(())
    }

    /// A table brought back after a restart: no stream is open, so every human seat is disconnected from `now`, which
    /// is when a bot's takeover timeout starts, and nobody is watching.
    pub fn restarted(&mut self, now: OffsetDateTime) {
        self.watching = 0;
        if self.kind == TableKind::Local {
            return;
        }
        let humans: Vec<usize> = self
            .lobby
            .occupied()
            .filter(|(_, seat)| {
                seat.kind == SeatKind::Human && seat.connection == Connection::Connected
            })
            .map(|(position, _)| position)
            .collect();
        for position in humans {
            let _ = self.disconnect(position, now);
        }
    }

    /// Clears the account of every seat for which `forgotten` says so: it no longer exists.
    pub fn forget_accounts(&mut self, forgotten: impl Fn(Uuid) -> bool) {
        self.lobby.forget_accounts(forgotten);
    }

    /// Marks the seat connected again; a seat already connected changes nothing.
    pub fn reconnect(&mut self, position: usize) -> Result<(), Refusal> {
        let seat = self.lobby.seat(position);
        if seat.is_some_and(|seat| seat.connection == Connection::Connected || seat.takeback) {
            return Ok(());
        }
        let at = self.last_activity;
        if let Some(Connection::Disconnected { since }) = seat.map(|seat| seat.connection) {
            let away = (at - since).max(time::Duration::ZERO);
            self.observer
                .seat_reconnected(self.kind, away.unsigned_abs());
        }
        self.emit(at, Event::Reconnected { seat: position })?;
        self.changed();
        Ok(())
    }

    /// Hands to bots the seats disconnected for at least `timeout`; the bots then play any turn they now hold.
    pub fn replace_expired_disconnections(
        &mut self,
        now: OffsetDateTime,
        timeout: Duration,
    ) -> Option<Outcome> {
        let taken = self
            .lobby
            .clone()
            .replace_expired_disconnections(now, timeout);
        if taken.is_empty() {
            return None;
        }
        // A public match between humans that is still being played: whoever's seat goes to a bot left it (US-231).
        let match_id = self
            .game
            .as_ref()
            .filter(|game| {
                !game.score.complete()
                    && self.kind == TableKind::Public
                    && self.lobby.variant() != Variant::Differenzler
                    && self.lobby.status() == Status::InProgress
                    && self.lobby.humans_only()
            })
            .map(|game| game.id);
        let lobby = &self.lobby;
        let leavers: Vec<Leaver> = match_id.map_or_else(Vec::new, |match_id| {
            taken
                .iter()
                .filter_map(|&position| {
                    let account = lobby.seat(position)?.account?;
                    Some(Leaver {
                        account,
                        match_id,
                        at: now,
                    })
                })
                .collect()
        });
        let timeout_ms = u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX);
        let match_in_play = self
            .game
            .as_ref()
            .is_some_and(|game| !game.score.complete())
            && self.lobby.status() == Status::InProgress;
        self.emit(now, Event::BotsTookOver { timeout_ms }).ok()?;
        for _ in &taken {
            self.observer.seat_taken_over(self.kind);
        }
        // Every human's seat is now a bot's: the match goes on without anyone, until a player comes back.
        if match_in_play && self.lobby.occupied().all(|(_, seat)| seat.played_by_bot()) {
            self.observer.match_abandoned(self.kind);
        }
        if let Err(error) = self.drive_bots(now) {
            tracing::warn!(table = %self.id, %error, "the bots could not take over");
        }
        let mut outcome = self.changed();
        outcome.leavers = leavers;
        Some(outcome)
    }

    /// The earliest moment something at this online table is due: the bots of a waiting public table, a disconnected
    /// seat's takeover, the collection of a shown trick. A local table has none.
    pub fn next_deadline(
        &self,
        reconnect_timeout: Duration,
        trick_review: Duration,
    ) -> Option<OffsetDateTime> {
        if self.kind == TableKind::Local {
            return None;
        }
        let bots = self
            .lobby
            .bot_fill_at()
            .filter(|_| !self.lobby.is_empty() && self.lobby.status() == Status::WaitingForPlayers);
        let takeovers = self
            .lobby
            .occupied()
            .filter_map(|(_, seat)| match seat.connection {
                Connection::Disconnected { since } => Some(since + reconnect_timeout),
                _ => None,
            });
        let trick = self.trick_shown.and_then(|(count, since)| {
            let board = self.board()?;
            (board.reviewing_completed_trick()
                && board.round_result().is_none()
                && board.completed_tricks() == count)
                .then(|| since + trick_review)
        });
        bots.into_iter().chain(takeovers).chain(trick).min()
    }

    /// What is due at `now` at an online table: bots fill a public table, take the seats disconnected for too long,
    /// and a trick shown long enough is collected. Returns what the changes left.
    pub fn tick(
        &mut self,
        now: OffsetDateTime,
        reconnect_timeout: Duration,
        trick_review: Duration,
    ) -> Vec<Outcome> {
        let mut outcomes = Vec::new();
        if self.kind == TableKind::Local {
            return outcomes;
        }
        self.fill_with_bots_if_due(now);
        outcomes.extend(self.replace_expired_disconnections(now, reconnect_timeout));
        if let Some(count) = self.trick_review_due(now, trick_review) {
            outcomes.extend(self.collect_trick(count, now));
        }
        outcomes
    }

    /// While an online table shows a completed trick for at least `review`, the count of completed tricks.
    pub fn trick_review_due(&self, now: OffsetDateTime, review: Duration) -> Option<usize> {
        let (count, since) = self.trick_shown?;
        let board = self.board()?;
        let shown = board.reviewing_completed_trick()
            && board.round_result().is_none()
            && board.completed_tricks() == count;
        (shown && since + review <= now).then_some(count)
    }

    /// Collects the completed trick, unless another one is shown by now; the bots then play up to a human's turn.
    pub fn collect_trick(
        &mut self,
        expected_tricks: usize,
        now: OffsetDateTime,
    ) -> Option<Outcome> {
        let board = self.board()?;
        if !board.reviewing_completed_trick() || board.completed_tricks() != expected_tricks {
            return None;
        }
        self.collect_trick_event(now).ok()?;
        if let Err(error) = self.drive_bots(now) {
            tracing::warn!(table = %self.id, %error, "the bots could not play after the trick");
        }
        Some(self.changed())
    }

    /// Takes a deleted account away from the table: it leaves a table still waiting for players, and a bot plays its
    /// seat, as "Deleted player", in a match. The match finished afterwards is recorded without it.
    pub fn release_account(&mut self, account: Uuid, now: OffsetDateTime) -> Outcome {
        if !self
            .lobby
            .occupied()
            .any(|(_, seat)| seat.account == Some(account))
        {
            return Outcome::default();
        }
        if let Err(error) = self.emit(now, Event::AccountReleased { account }) {
            tracing::warn!(table = %self.id, %error, "the account could not be released");
            return Outcome::default();
        }
        if self.lobby.status() == Status::InProgress
            && let Err(error) = self.drive_bots(now)
        {
            tracing::warn!(table = %self.id, %error, "the bots could not take over");
        }
        self.changed()
    }
}

/// The id of a deal, from the table, the count of its deals and the count of deals of the auction (a redeal after four
/// passes is another deal), so that a table rebuilt from its events has the same ids. Every client reads it, so it must
/// never be made from the deal's seed, which gives every hand away.
fn deal_id(table: Uuid, dealt: u32, deals: u32) -> Uuid {
    Uuid::from_u64_pair(
        table.as_u64_pair().0,
        u64::from(dealt) << 32 | u64::from(deals),
    )
}
