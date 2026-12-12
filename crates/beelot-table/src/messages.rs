//! Every text the tables and the server send to a player: a code, its parameters and the English sentence. The
//! frontend renders the code in the player's language (`i18n-messages.js`); the English stays in the responses for
//! one release, for pages loaded before the deploy. Rewording an English sentence changes nothing for the other
//! languages, and a code the frontend does not know fails its tests (see `catalogue`).

use std::borrow::Cow;
use std::collections::BTreeMap;

use beelot_game::Trump;
use beelot_game::bidding::{BiddingState, CallType, SeatCall};
use beelot_game::board::{BeloteDeclaration, GameBoard};
use beelot_game::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurPlay, Order};
use beelot_game::scoring::KAPUT_BID;
use beelot_game::{PilottaRules, Variant};
use serde::Serialize;

/// What the wire carries beside an English sentence: the code and its parameters (names, values, suits).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Coded {
    pub code: &'static str,
    pub params: BTreeMap<&'static str, String>,
}

/// A text for a player: its code, its parameters and its English sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub code: &'static str,
    pub params: BTreeMap<&'static str, String>,
    english: Cow<'static, str>,
}

impl Message {
    const fn fixed(code: &'static str, english: &'static str) -> Self {
        Message {
            code,
            params: BTreeMap::new(),
            english: Cow::Borrowed(english),
        }
    }

    fn with<const N: usize>(
        code: &'static str,
        english: String,
        params: [(&'static str, String); N],
    ) -> Self {
        Message {
            code,
            params: params.into_iter().collect(),
            english: Cow::Owned(english),
        }
    }

    /// The English sentence.
    pub fn english(&self) -> &str {
        &self.english
    }

    /// The code and the parameters, as they are sent.
    pub fn coded(&self) -> Coded {
        Coded {
            code: self.code,
            params: self.params.clone(),
        }
    }
}

impl std::fmt::Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.english())
    }
}

macro_rules! fixed_messages {
    ($($(#[$doc:meta])* $name:ident = $code:literal, $english:literal;)*) => {
        $($(#[$doc])* pub const $name: Message = Message::fixed($code, $english);)*

        /// Every message that takes no parameter.
        fn fixed_messages() -> Vec<Message> {
            vec![$($name),*]
        }
    };
}

fixed_messages! {
    TABLE_CLOSED = "table-closed", "This table does not exist.";
    ALREADY_STARTED = "already-started", "This table has already started.";
    TABLE_FULL = "table-full", "This table is full.";
    NOT_SEATED = "not-seated", "You are not seated at this table.";
    SEATS_ASSIGNED = "seats-assigned", "Seats are assigned at public tables.";
    NO_SUCH_SEAT = "no-such-seat", "That seat does not exist.";
    SEAT_TAKEN = "seat-taken", "That seat is taken.";
    OWNER_STARTS = "owner-starts", "Only the table owner can start the game.";
    FOUR_READY_PLAYERS = "four-ready-players", "Four ready players are required to start the game.";
    READY_FOR_BOTS = "ready-for-bots", "Every seated player must be ready to start with bots.";
    OWNER_SETS_TIMER = "owner-sets-timer", "Only the table owner can change the turn timer.";
    TIMER_LOCKED = "timer-locked", "The turn timer cannot change after the game starts.";
    TIMER_CHOICES = "timer-choices", "Choose no timer, 30 seconds, or 60 seconds.";
    PUBLIC_ANNOUNCEMENTS = "public-announcements", "Public tables always play with announcements.";
    OWNER_SETS_ANNOUNCEMENTS = "owner-sets-announcements", "Only the table owner can change announcements.";
    ANNOUNCEMENTS_LOCKED = "announcements-locked", "Announcements cannot change after the game starts.";
    PUBLIC_ALL_TRUMPS = "public-all-trumps", "Public tables always play with tout-atout and sans-atout.";
    OWNER_SETS_ALL_TRUMPS = "owner-sets-all-trumps", "Only the table owner can change tout-atout and sans-atout.";
    ALL_TRUMPS_LOCKED = "all-trumps-locked", "Tout-atout and sans-atout cannot change after the game starts.";
    ALL_TRUMPS_NOT_PLAYED = "all-trumps-not-played", "Tout-atout and sans-atout are not played at this table.";
    PUBLIC_KLAVERJAS_RULES = "public-klaverjas-rules", "Public tables always play Klaverjas with the Amsterdam rules.";
    OWNER_SETS_KLAVERJAS_RULES = "owner-sets-klaverjas-rules", "Only the table owner can change the Klaverjas rules.";
    KLAVERJAS_RULES_LOCKED = "klaverjas-rules-locked", "The Klaverjas rules cannot change after the game starts.";
    PUBLIC_CLASSIC_RULES = "public-classic-rules", "Public tables always play Classic Belote with the classic rules.";
    OWNER_SETS_CLASSIC_RULES = "owner-sets-classic-rules", "Only the table owner can change the Classic rules.";
    CLASSIC_RULES_LOCKED = "classic-rules-locked", "The Classic rules cannot change after the game starts.";
    PUBLIC_PILOTTA_RULES = "public-pilotta-rules", "Public tables always play Pilotta with the Cypriot rules.";
    OWNER_SETS_PILOTTA_RULES = "owner-sets-pilotta-rules", "Only the table owner can change the Pilotta rules.";
    PILOTTA_RULES_LOCKED = "pilotta-rules-locked", "The Pilotta rules cannot change after the game starts.";
    SCHIEBEN_ONLY_IN_SCHIEBER = "schieben-only-in-schieber", "Only in Schieber can you push the choice to your partner.";
    PUBLIC_SCHIEBER_RULES = "public-schieber-rules", "Public tables always play Schieber with the multipliers.";
    OWNER_SETS_SCHIEBER_RULES = "owner-sets-schieber-rules", "Only the table owner can change the Schieber rules.";
    SCHIEBER_RULES_LOCKED = "schieber-rules-locked", "The Schieber rules cannot change after the game starts.";
    PUBLIC_TARGET = "public-target", "Public tables always play to 1,000 points.";
    OWNER_SETS_TARGET = "owner-sets-target", "Only the table owner can change the match target.";
    TARGET_LOCKED = "target-locked", "The match target cannot change after the game starts.";
    TARGET_CHOICES = "target-choices", "The match target must be 500, 1,000, 1,500 or 2,000 points.";
    PILOTTA_TARGET_CHOICES = "pilotta-target-choices", "The match target must be 101, 151, 201, 251, 301, 351 or 401 points.";
    BAZAR_BLOT_TARGET_CHOICES = "bazar-blot-target-choices", "The match target must be 101, 151, 201 or 301 points.";
    SCHIEBER_TARGET_CHOICES = "schieber-target-choices", "The match target must be 1,500, 2,500 or 3,000 points.";
    SCHIEBER_SINGLE_TARGET_CHOICES = "schieber-single-target-choices", "Without multipliers, the match target must be 1,000 or 1,500 points.";
    COIFFEUR_NO_TARGET = "coiffeur-no-target", "A Coiffeur match has no target: it ends when both slates are full.";
    CELL_FILLED = "cell-filled", "Your team has already played this contract.";
    PLAY_DOES_NOT_FIT_CELL = "play-does-not-fit-cell", "Play this cell's own contract; only a joker plays any contract.";
    COIFFEUR_CHOICE_ONLY_IN_COIFFEUR = "coiffeur-choice-only-in-coiffeur", "Only in Coiffeur do you choose a contract of your slate.";
    PREDICTION_ONLY_IN_DIFFERENZLER = "prediction-only-in-differenzler", "Only in Differenzler do you predict your points.";
    PREDICTION_TOO_HIGH = "prediction-too-high", "Predict from 0 to 157 points.";
    PLAYER_COUNT_ONLY_IN_DIFFERENZLER = "player-count-only-in-differenzler", "Only a Differenzler table chooses how many play.";
    PUBLIC_PLAYER_COUNT = "public-player-count", "Public tables are always played by four.";
    OWNER_SETS_PLAYER_COUNT = "owner-sets-player-count", "Only the table owner can change the number of players.";
    PLAYER_COUNT_LOCKED = "player-count-locked", "The number of players cannot change after the game starts.";
    INVALID_PLAYER_COUNT = "invalid-player-count", "Differenzler is played by three or four.";
    TOO_MANY_SEATED = "too-many-seated", "The fourth seat is taken: three can play only once it is free.";
    DIFFERENZLER_NO_TARGET = "differenzler-no-target", "A Differenzler match has no target: it ends after twelve deals.";
    BOT_TOOK_OVER = "bot-took-over", "A bot has taken over this seat for the rest of the match.";

    NAME_REQUIRED = "name-required", "Enter a player name.";
    NAME_TOO_LONG = "name-too-long", "Player names are limited to 30 characters.";
    FOUR_SEATS = "four-seats", "Fill in the four seats.";
    TWO_PLAYERS = "two-players", "Pass and play needs at least two players.";
    DIFFERENT_NAMES = "different-names", "Each player needs a different name.";

    NOT_YOUR_TURN_TO_BID = "not-your-turn-to-bid", "It is not your turn to bid.";
    NOT_YOUR_TURN_TO_PLAY = "not-your-turn-to-play", "It is not your turn to play.";
    /// At a local table, when a bot is to act.
    NOT_YOUR_TURN = "not-your-turn", "It is not your turn.";
    NO_HINT = "no-hint", "There is no hint to give now.";
    PUBLIC_SPECTATORS = "public-spectators", "Public tables do not take spectators.";
    OWNER_SETS_SPECTATORS = "owner-sets-spectators", "Only the table owner can allow spectators.";
    SPECTATORS_LOCKED = "spectators-locked", "Spectators can only be allowed before the game starts.";
    NO_SPECTATORS = "no-spectators", "This table does not allow spectators.";
    TOO_MANY_SPECTATORS = "too-many-spectators", "This table has enough spectators.";
    SPECTATOR_READ_ONLY = "spectator-read-only", "Spectators can only watch.";
    INVITE_OWNER_ONLY = "invite-owner-only", "Only the owner of a table that has not started can invite friends.";
    NO_REVIEW = "no-review", "There is no finished round to analyse.";
    ILLEGAL_CARD = "illegal-card", "That card is not a legal play.";
    TUTORIAL_CARD = "tutorial-card", "That is not the card the coach asked for.";
    TUTORIAL_CALL = "tutorial-call", "That is not the call the coach asked for.";
    ROUND_ENDED = "round-ended", "This round has ended.";
    NO_COMPLETED_TRICK = "no-completed-trick", "There is no completed trick to continue from.";
    CONTRACT_ONLY_IN_CONTREE = "contract-only-in-contree", "Contract bids are only available in Contrée.";
    TRUMP_CHOICE_ONLY_IN_CLASSIC = "trump-choice-only-in-classic", "Choose a contract value and suit in Contrée.";
    AUCTION_ENDED = "auction-ended", "The auction has ended.";
    DEALER_MUST_CHOOSE_TRUMP = "dealer-must-choose-trump", "The dealer may not pass: name the trump suit.";
    MUST_TAKE_UPTURNED_SUIT = "must-take-upturned-suit", "In the first round, you may only accept the upturned suit.";
    MUST_CHOOSE_ANOTHER_SUIT = "must-choose-another-suit", "Choose a suit other than the upturned suit.";
    MUST_CHOOSE = "must-choose", "Your partner pushed the choice to you: choose the trump, Obenabe or Undenufe.";
    INVALID_BID = "invalid-bid", "A Contrée bid must be from 80 to 160 in steps of 10.";
    BID_TOO_LOW = "bid-too-low", "Your bid must be higher than the current contract.";
    COINCHE_NOT_ALLOWED = "coinche-not-allowed", "Only an opponent of the declaring team may coinche.";
    RECONTRA_NOT_ALLOWED = "recontra-not-allowed", "Only the bidding team may answer a contra with recontra.";
    BIDDING_CLOSED = "bidding-closed", "After a contra nobody may bid: pass or say recontra.";
    SUIT_REQUIRED = "suit-required", "Choose a trump suit for the contract.";

    NOT_STARTED = "not-started", "This game has not started.";
    AUCTION_NOT_FINISHED = "auction-not-finished", "The auction has not finished.";
    ROUND_NOT_FINISHED = "round-not-finished", "The current round is not finished.";
    MATCH_ENDED = "match-ended", "This match has ended. Start a rematch.";
    DAILY_OVER = "daily-over", "Today's daily deal is finished.";
    DAILY_PLAYED = "daily-played", "You have already played today's deal.";
    UNDO_UNAVAILABLE = "undo-unavailable", "There is nothing to undo.";
    UNDO_LIMIT_REACHED = "undo-limit-reached", "No undo is left for this match.";
    UNDO_TOO_LATE = "undo-too-late", "It is too late to undo that card.";
    REACTIONS_CLOSED = "reactions-closed", "Reactions open once the game starts.";
    SLOW_DOWN = "slow-down", "Slow down: wait a moment before reacting again.";
    INVALID_CODE = "invalid-code", "The invitation code is invalid.";

    // Sent by the routes outside a table, and by the error responses.
    NOT_FOUND = "not-found", "Not found.";
    BAD_REQUEST = "bad-request", "The request is not valid.";
    FORBIDDEN = "forbidden", "Forbidden";
    REAUTHENTICATE = "reauthenticate", "Sign in again to delete your account.";
    PAYLOAD_TOO_LARGE = "payload-too-large", "The request is too large.";
    RATE_LIMITED = "rate-limited", "Too many requests. Please slow down.";
    BUSY = "capacity-exceeded", "The server is busy. Please try again later.";
    SOLVER_BUSY = "solver-busy", "Hints and analyses are busy. Please try again in a moment.";
    INTERNAL = "internal", "Something went wrong. Please try again.";
    TABLE_UNAUTHORIZED = "unauthorized", "You are not authorized for this table.";
    SIGN_IN_FIRST = "sign-in-first", "Sign in first.";
    SIGN_IN_LEADERBOARD = "sign-in-leaderboard", "Sign in to choose whether you appear on the leaderboard.";
    SIGN_IN_STATISTICS = "sign-in-statistics", "Sign in to see your statistics.";
    SIGN_IN_RATING = "sign-in-rating", "Sign in to see your rating.";
    SIGN_IN_NAME = "sign-in-name", "Sign in to change your name.";
    SIGN_IN_FRIENDS = "sign-in-friends", "Sign in to use friends.";
    INVALID_FRIEND_LINK = "invalid-friend-link", "This friend link is not valid.";
    OWN_FRIEND_LINK = "own-friend-link", "This is your own friend link.";
    NOT_A_FRIEND = "not-a-friend", "You can only invite your friends.";
}

fn trump_display(trump: Option<Trump>) -> &'static str {
    trump.map_or("", Trump::display_name)
}

fn trump_param(trump: Option<Trump>) -> String {
    trump.map_or_else(String::new, |trump| trump_name(trump).to_owned())
}

/// A Contrée bid is 80 or more and a Bazar Blot bid 8 or more (US-216); below that, the bid is a Bulgarian game
/// (US-215), named without a value.
const BULGARIAN_BID_LIMIT: i32 = 8;

/// `Pass`.
pub fn call_pass() -> Message {
    Message::fixed("call-pass", "Pass")
}

/// Schieber's push of the choice to the partner (US-220).
pub fn call_schieben() -> Message {
    Message::fixed("call-schieben", "Schieben")
}

/// `Coinche!`.
pub fn call_coinche() -> Message {
    Message::fixed("call-coinche", "Coinche!")
}

/// `Contra!`, Bazar Blot's coinche (US-216).
pub fn call_contra() -> Message {
    Message::fixed("call-contra", "Contra!")
}

/// `Recontra!`.
pub fn call_recontra() -> Message {
    Message::fixed("call-recontra", "Recontra!")
}

/// Pilotta's double (US-217), by step: 1 the double, 2 the redouble, and in Vida 3 and 4 the third and fourth.
fn call_double(step: i32, rules: PilottaRules) -> Message {
    match (rules, step) {
        (PilottaRules::Pilotta, 1) => Message::fixed("call-double", "Double!"),
        (PilottaRules::Pilotta, _) => Message::fixed("call-redouble", "Redouble!"),
        (PilottaRules::Vida, 1) => Message::fixed("call-vida", "Vida!"),
        (PilottaRules::Vida, 2) => Message::fixed("call-kontra-vida", "Kontra vida!"),
        (PilottaRules::Vida, 3) => Message::fixed("call-third-vida", "Third vida!"),
        (PilottaRules::Vida, _) => Message::fixed("call-fourth-vida", "Fourth vida!"),
    }
}

/// Whether the bid is Bazar Blot's kaput (US-216): Pilotta's 25 is a bid of 250 points.
fn is_kaput(variant: Variant, value: i32) -> bool {
    variant == Variant::BazarBlot && value == KAPUT_BID
}

/// `90 Hearts`; `Kaput Hearts` for Bazar Blot's bid of every trick.
pub fn call_bid(variant: Variant, value: i32, trump: Option<Trump>) -> Message {
    if value < BULGARIAN_BID_LIMIT {
        return call_trump(trump);
    }
    if is_kaput(variant, value) {
        return Message::with(
            "call-kaput",
            format!("Kaput {}", trump_display(trump)),
            [("trump", trump_param(trump))],
        );
    }
    Message::with(
        "call-bid",
        format!("{value} {}", trump_display(trump)),
        [("value", value.to_string()), ("trump", trump_param(trump))],
    )
}

/// The suit a player chose to play with: `Hearts`.
pub fn call_trump(trump: Option<Trump>) -> Message {
    Message::with(
        "call-trump",
        trump_display(trump).to_owned(),
        [("trump", trump_param(trump))],
    )
}

/// A call as players read it: `Pass`, `90 Hearts`, `Hearts` for a chosen trump, `Coinche!`, in Bazar Blot `Contra!`
/// and `Recontra!`, and in Pilotta the step of the double its call's value holds, named by the rule set (US-217). In
/// Coiffeur (US-221), the choice is named by its play, given in `coiffeur`: the call holds only the first trick's mode.
pub fn call_label(
    call: &SeatCall,
    variant: Variant,
    rules: PilottaRules,
    coiffeur: Option<CoiffeurChoice>,
) -> Message {
    match call.r#type {
        CallType::Trump if variant == Variant::Coiffeur && coiffeur.is_some() => {
            call_coiffeur(coiffeur.expect("a Coiffeur choice").play)
        }
        CallType::Pass if variant.chooses_by_push() => call_schieben(),
        CallType::Pass => call_pass(),
        CallType::Bid => call_bid(variant, call.value, call.trump),
        CallType::Trump => call_trump(call.trump),
        CallType::Coinche | CallType::Recontra if variant == Variant::Pilotta => {
            call_double(call.value.max(1), rules)
        }
        CallType::Coinche if variant == Variant::BazarBlot => call_contra(),
        CallType::Coinche => call_coinche(),
        CallType::Recontra => call_recontra(),
        CallType::Predict => call_prediction(call.value),
    }
}

/// Differenzler: the points a player predicted, as their call reads: `40` (US-222).
pub fn call_prediction(points: i32) -> Message {
    Message::with(
        "call-prediction",
        points.to_string(),
        [("value", points.to_string())],
    )
}

/// Differenzler: the first line of a deal, naming the trump the dealer's last card shows.
pub fn auction_trump_card(suit: beelot_game::Suit) -> Message {
    let trump = Some(Trump::from(suit));
    Message::with(
        "auction-trump-card",
        format!(
            "{} are trump. Predict the card points you will take, from 0 to 157.",
            trump_display(trump)
        ),
        [("trump", trump_param(trump))],
    )
}

/// Differenzler: a player's prediction, which the English text calls an announcement.
pub fn auction_predicts(name: &str, points: i32) -> Message {
    Message::with(
        "auction-predicts",
        format!("{name} announces {points} points."),
        [("name", name.to_owned()), ("value", points.to_string())],
    )
}

/// The first line of an auction: eight (Contrée) or five (Classic) cards dealt.
pub fn auction_dealt(variant: Variant) -> Message {
    match variant {
        Variant::Contree => Message::fixed(
            "auction-dealt-contree",
            "Eight cards have been dealt. Bid from 80 to 160 or pass.",
        ),
        Variant::Bela => Message::fixed(
            "auction-dealt-bela",
            "Six cards have been dealt. Name the trump suit or say dalje (pass).",
        ),
        Variant::Bulgarian => Message::fixed(
            "auction-dealt-bulgarian",
            "Eight cards have been dealt. Bid a game, from clubs to all trumps, or pass.",
        ),
        Variant::Klaverjas => Message::fixed(
            "auction-dealt-klaverjas",
            "Eight cards have been dealt. Play, naming the trump suit, or pass.",
        ),
        Variant::Classic => Message::fixed(
            "auction-dealt-classic",
            "Five cards have been dealt. Accept the upturned suit or pass.",
        ),
        Variant::Klaberjass => Message::fixed(
            "auction-dealt-klaberjass",
            "Six cards have been dealt. Accept the upturned suit or pass.",
        ),
        Variant::BazarBlot => Message::fixed(
            "auction-dealt-bazar-blot",
            "Eight cards have been dealt. Bid from 8 to 24 or kaput, or pass.",
        ),
        Variant::Pilotta => Message::fixed(
            "auction-dealt-pilotta",
            "Eight cards have been dealt. Bid from 8 to 25 tens of points in a suit, or pass.",
        ),
        Variant::Schieber => Message::fixed(
            "auction-dealt-schieber",
            "Nine cards have been dealt. Choose the trump, Obenabe or Undenufe, or push to your partner.",
        ),
        Variant::Coiffeur => Message::fixed(
            "auction-dealt-coiffeur",
            "Nine cards have been dealt. Choose a contract of your slate, or push to your partner.",
        ),
        Variant::Differenzler => Message::fixed(
            "auction-dealt-differenzler",
            "Predict the card points you will take, from 0 to 157.",
        ),
    }
}

/// The line after every seat passed: the cards are dealt again.
pub fn auction_redealt(variant: Variant) -> Message {
    match variant {
        Variant::Contree => Message::fixed(
            "auction-redealt-contree",
            "Everyone passed. The cards have been redealt.",
        ),
        Variant::Bulgarian => Message::fixed(
            "auction-redealt-bulgarian",
            "Everyone passed. The cards have been redealt.",
        ),
        Variant::BazarBlot => Message::fixed(
            "auction-redealt-bazar-blot",
            "Everyone passed. The cards have been redealt.",
        ),
        Variant::Pilotta => Message::fixed(
            "auction-redealt-pilotta",
            "Everyone passed. The cards have been redealt.",
        ),
        // A Bela or Klaverjas dealer cannot pass, and a Schieber trump is always chosen, so their auctions are never
        // redealt; the text is the Classic one.
        Variant::Bela
        | Variant::Klaverjas
        | Variant::Schieber
        | Variant::Coiffeur
        | Variant::Differenzler
        | Variant::Classic => Message::fixed(
            "auction-redealt-classic",
            "Everyone passed twice. The cards have been redealt.",
        ),
        Variant::Klaberjass => Message::fixed(
            "auction-redealt-klaberjass",
            "Both players passed twice. The cards have been redealt.",
        ),
    }
}

/// A player who left public matches before waits before joining another public table (US-231): `minutes`, rounded up.
pub fn leaver_wait(minutes: u64) -> Message {
    Message::with(
        "leaver-wait",
        format!(
            "You left public matches recently: wait about {minutes} min before joining another public table."
        ),
        [("minutes", minutes.to_string())],
    )
}

pub fn auction_deciding(name: &str) -> Message {
    Message::with(
        "auction-deciding",
        format!("{name} is deciding."),
        [("name", name.to_owned())],
    )
}

pub fn auction_bid(variant: Variant, name: &str, value: i32, trump: Option<Trump>) -> Message {
    if is_kaput(variant, value) {
        return Message::with(
            "auction-kaput",
            format!("{name} bids kaput in {}.", trump_display(trump)),
            [("name", name.to_owned()), ("trump", trump_param(trump))],
        );
    }
    if value < BULGARIAN_BID_LIMIT {
        return Message::with(
            "auction-game",
            format!("{name} bids {}.", trump_display(trump)),
            [("name", name.to_owned()), ("trump", trump_param(trump))],
        );
    }
    Message::with(
        "auction-bid",
        format!("{name} bids {value} {}.", trump_display(trump)),
        [
            ("name", name.to_owned()),
            ("value", value.to_string()),
            ("trump", trump_param(trump)),
        ],
    )
}

pub fn auction_coinche(name: &str) -> Message {
    Message::with(
        "auction-coinche",
        format!("{name} coinches the contract."),
        [("name", name.to_owned())],
    )
}

/// Bazar Blot (US-216): an opponent said contra.
pub fn auction_contra(name: &str) -> Message {
    Message::with(
        "auction-contra",
        format!("{name} says contra."),
        [("name", name.to_owned())],
    )
}

/// Bazar Blot: the bidding team answered recontra.
pub fn auction_recontra(name: &str) -> Message {
    Message::with(
        "auction-recontra",
        format!("{name} says recontra."),
        [("name", name.to_owned())],
    )
}

/// Pilotta (US-217): a step of the double, named by the rule set.
fn auction_double(name: &str, step: i32, rules: PilottaRules) -> Message {
    let (code, text) = match (rules, step) {
        (PilottaRules::Pilotta, 1) => (
            "auction-double",
            format!("{name} doubles: the bidding is closed."),
        ),
        (PilottaRules::Pilotta, _) => ("auction-redouble", format!("{name} redoubles.")),
        (PilottaRules::Vida, 1) => (
            "auction-vida",
            format!("{name} says vida: the bidding is closed."),
        ),
        (PilottaRules::Vida, 2) => ("auction-kontra-vida", format!("{name} says kontra vida.")),
        (PilottaRules::Vida, 3) => ("auction-third-vida", format!("{name} says third vida.")),
        (PilottaRules::Vida, _) => ("auction-fourth-vida", format!("{name} says fourth vida.")),
    };
    Message::with(code, text, [("name", name.to_owned())])
}

/// Classic Belote, after four passes: any trump but the upturned suit.
pub fn auction_choose_trump(upturned: beelot_game::Suit) -> Message {
    Message::with(
        "auction-choose-trump",
        format!(
            "Everyone passed. Choose any trump suit except {}.",
            suit_name(upturned)
        ),
        [("suit", suit_name(upturned).to_owned())],
    )
}

pub fn auction_accepted(variant: Variant, value: i32, trump: Option<Trump>) -> Message {
    if is_kaput(variant, value) {
        return Message::with(
            "auction-kaput-accepted",
            format!("The kaput in {} is accepted.", trump_display(trump)),
            [("trump", trump_param(trump))],
        );
    }
    if value < BULGARIAN_BID_LIMIT {
        return Message::with(
            "auction-game-accepted",
            format!("The {} game is accepted.", trump_display(trump)),
            [("trump", trump_param(trump))],
        );
    }
    Message::with(
        "auction-accepted",
        format!("The {value} {} contract is accepted.", trump_display(trump)),
        [("value", value.to_string()), ("trump", trump_param(trump))],
    )
}

/// Schieber (US-220): forehand pushed the choice of the trump to their partner.
pub fn auction_schieben(name: &str) -> Message {
    Message::with(
        "auction-schieben",
        format!("{name} pushes to their partner."),
        [("name", name.to_owned())],
    )
}

/// Schieber: the chooser named the trump, Obenabe or Undenufe.
pub fn auction_chooses(name: &str, trump: Option<Trump>) -> Message {
    Message::with(
        "auction-chooses",
        format!("{name} chooses {}.", jass_mode_display(trump)),
        [("name", name.to_owned()), ("trump", trump_param(trump))],
    )
}

/// Coiffeur (US-221): the play's upper-case name, the parameter the frontend names it from: a suit, `OBENABE`,
/// `UNDENUFE`, or `SLALOM_TOP_DOWN`, `GUSTAV_BOTTOM_UP` and the like with the order played first.
pub fn coiffeur_play_name(play: CoiffeurPlay) -> &'static str {
    match play {
        CoiffeurPlay::Suit { suit } => suit_name(suit),
        CoiffeurPlay::Obenabe => "OBENABE",
        CoiffeurPlay::Undenufe => "UNDENUFE",
        CoiffeurPlay::Slalom {
            first: Order::TopDown,
        } => "SLALOM_TOP_DOWN",
        CoiffeurPlay::Slalom {
            first: Order::BottomUp,
        } => "SLALOM_BOTTOM_UP",
        CoiffeurPlay::Gustav {
            first: Order::TopDown,
        } => "GUSTAV_TOP_DOWN",
        CoiffeurPlay::Gustav {
            first: Order::BottomUp,
        } => "GUSTAV_BOTTOM_UP",
    }
}

/// A Coiffeur play as players name it in English.
fn coiffeur_play_display(play: CoiffeurPlay) -> &'static str {
    match play {
        CoiffeurPlay::Suit { suit } => Trump::from(suit).display_name(),
        CoiffeurPlay::Obenabe => "Obenabe",
        CoiffeurPlay::Undenufe => "Undenufe",
        CoiffeurPlay::Slalom {
            first: Order::TopDown,
        } => "Slalom from Obenabe",
        CoiffeurPlay::Slalom {
            first: Order::BottomUp,
        } => "Slalom from Undenufe",
        CoiffeurPlay::Gustav {
            first: Order::TopDown,
        } => "Gustav from Obenabe",
        CoiffeurPlay::Gustav {
            first: Order::BottomUp,
        } => "Gustav from Undenufe",
    }
}

/// Coiffeur: the call of a choice, named by its play: `Slalom from Obenabe`.
pub fn call_coiffeur(play: CoiffeurPlay) -> Message {
    Message::with(
        "call-coiffeur",
        coiffeur_play_display(play).to_owned(),
        [("play", coiffeur_play_name(play).to_owned())],
    )
}

/// Coiffeur: the chooser named a cell of the slate, or played a joker as another contract.
pub fn auction_chooses_coiffeur(name: &str, choice: CoiffeurChoice) -> Message {
    let play = coiffeur_play_display(choice.play);
    let params = [
        ("name", name.to_owned()),
        ("play", coiffeur_play_name(choice.play).to_owned()),
    ];
    if choice.cell.is_joker() {
        Message::with(
            "auction-joker",
            format!("{name} plays a joker as {play}."),
            params,
        )
    } else {
        Message::with(
            "auction-chooses-coiffeur",
            format!("{name} chooses {play}."),
            params,
        )
    }
}

/// A Jass mode as players name it: the suit, Obenabe or Undenufe.
fn jass_mode_display(trump: Option<Trump>) -> &'static str {
    match trump {
        Some(Trump::NoTrumps) => "Obenabe",
        Some(Trump::BottomUp) => "Undenufe",
        other => trump_display(other),
    }
}

/// Schieber: the King and Queen of trumps, announced with the second of them (US-220).
pub fn declared_stoeck(name: &str) -> Message {
    Message::with(
        "declared-stoeck",
        format!("{name} declares Stöck."),
        [("name", name.to_owned())],
    )
}

pub fn declared_belote(name: &str) -> Message {
    Message::with(
        "declared-belote",
        format!("{name} declares Belote."),
        [("name", name.to_owned())],
    )
}

pub fn declared_rebelote(name: &str) -> Message {
    Message::with(
        "declared-rebelote",
        format!("{name} declares Rebelote: 20 bonus points."),
        [("name", name.to_owned())],
    )
}

/// Pilotta's Belote (US-217): the first of the King and Queen of trumps.
pub fn declared_pilotta(name: &str) -> Message {
    Message::with(
        "declared-pilotta",
        format!("{name} declares Pilotta."),
        [("name", name.to_owned())],
    )
}

/// Pilotta: the second of the King and Queen of trumps.
pub fn declared_repilotta(name: &str) -> Message {
    Message::with(
        "declared-repilotta",
        format!("{name} declares Re-Pilotta: 20 bonus points."),
        [("name", name.to_owned())],
    )
}

/// What the auction says now, after each call. Choosing a trump leaves the message
/// as it was.
pub fn auction_message(
    bidding: &BiddingState,
    variant: Variant,
    name: impl Fn(usize) -> String,
) -> Message {
    let auction = bidding.auction();
    if variant.chooses_by_push() {
        return match auction.last() {
            None => auction_dealt(variant),
            Some(call) if call.r#type == CallType::Pass => auction_schieben(&name(call.seat)),
            Some(call) if variant == Variant::Coiffeur => {
                match bidding.completed_board().and_then(GameBoard::coiffeur) {
                    Some(choice) => auction_chooses_coiffeur(&name(call.seat), choice),
                    None => auction_dealt(variant),
                }
            }
            Some(call) => auction_chooses(&name(call.seat), call.trump),
        };
    }
    if variant == Variant::Differenzler {
        return match (auction.last(), bidding.upturned_card()) {
            (Some(call), _) => auction_predicts(&name(call.seat), call.value),
            (None, Some(card)) => auction_trump_card(card.suit),
            (None, None) => auction_dealt(variant),
        };
    }
    let Some(index) = auction
        .iter()
        .rposition(|call| call.r#type != CallType::Trump)
    else {
        return if bidding.deals() > 1 {
            auction_redealt(variant)
        } else {
            auction_dealt(variant)
        };
    };
    let call = &auction[index];
    let deciding = || {
        let next = bidding
            .classic_rules()
            .direction
            .next(call.seat, variant.seat_count());
        auction_deciding(&name(next))
    };
    match call.r#type {
        CallType::Bid => auction_bid(variant, &name(call.seat), call.value, call.trump),
        CallType::Coinche | CallType::Recontra if variant == Variant::Pilotta => {
            auction_double(&name(call.seat), call.value.max(1), bidding.pilotta_rules())
        }
        CallType::Coinche if variant == Variant::BazarBlot => auction_contra(&name(call.seat)),
        CallType::Coinche => auction_coinche(&name(call.seat)),
        CallType::Recontra => auction_recontra(&name(call.seat)),
        // After a contra or a double, the answering team's players speak in turn, the opponent between them skipped.
        CallType::Pass
            if matches!(variant, Variant::BazarBlot | Variant::Pilotta)
                && bidding.coinched()
                && bidding.completed_board().is_none() =>
        {
            auction_deciding(&name(bidding.active_seat()))
        }
        CallType::Pass
            if matches!(variant, Variant::Classic | Variant::Klaberjass)
                && index + 1 == variant.seat_count()
                && bidding.round() == 2 =>
        {
            let upturned = bidding
                .upturned_card()
                .expect("Classic Belote turns a card up");
            auction_choose_trump(upturned.suit)
        }
        CallType::Pass
            if matches!(
                variant,
                Variant::Contree | Variant::Bulgarian | Variant::BazarBlot | Variant::Pilotta
            ) && bidding.completed_board().is_some() =>
        {
            auction_accepted(variant, bidding.highest_bid(), bidding.highest_bid_suit())
        }
        // Differenzler is answered above.
        CallType::Pass | CallType::Trump | CallType::Predict => deciding(),
    }
}

/// The suit's upper-case name: `HEARTS`.
pub fn suit_name(suit: beelot_game::Suit) -> &'static str {
    match suit {
        beelot_game::Suit::Clubs => "CLUBS",
        beelot_game::Suit::Diamonds => "DIAMONDS",
        beelot_game::Suit::Hearts => "HEARTS",
        beelot_game::Suit::Spades => "SPADES",
    }
}

/// The trump's upper-case name: `HEARTS`, `ALL_TRUMPS` or `NO_TRUMPS`.
pub fn trump_name(trump: Trump) -> &'static str {
    match trump {
        Trump::AllTrumps => "ALL_TRUMPS",
        Trump::NoTrumps => "NO_TRUMPS",
        Trump::BottomUp => "BOTTOM_UP",
        suit => suit_name(suit.suit().expect("a suit contract")),
    }
}

/// The latest Belote announcement of the round, once its first card is played.
pub fn declaration(board: &GameBoard, name: impl Fn(usize) -> String) -> Option<Message> {
    board
        .last_belote()
        .and_then(|BeloteDeclaration { seat, rebelote }| {
            Some(match (board.variant(), rebelote) {
                // Stöck is said with the second card.
                (Variant::Schieber, false) => return None,
                (Variant::Schieber, true) => declared_stoeck(&name(seat)),
                (Variant::Pilotta, false) => declared_pilotta(&name(seat)),
                (Variant::Pilotta, true) => declared_repilotta(&name(seat)),
                (_, false) => declared_belote(&name(seat)),
                (_, true) => declared_rebelote(&name(seat)),
            })
        })
}

/// Every message the server can send, with samples for those that take parameters: the list the frontend tests
/// check against its dictionaries (`frontend-tests/fixtures/message-catalogue.json`).
pub fn catalogue() -> Vec<Message> {
    const TRUMPS: [Trump; 6] = [
        Trump::Clubs,
        Trump::Diamonds,
        Trump::Hearts,
        Trump::Spades,
        Trump::AllTrumps,
        Trump::NoTrumps,
    ];
    let mut all = fixed_messages();
    all.push(call_pass());
    all.push(call_schieben());
    all.push(call_coinche());
    all.push(call_contra());
    all.push(call_recontra());
    for rules in [PilottaRules::Pilotta, PilottaRules::Vida] {
        for step in 1..=i32::from(rules.max_doublings()) {
            all.push(call_double(step, rules));
            for name in ["You", "Chloe"] {
                all.push(auction_double(name, step, rules));
            }
        }
    }
    for trump in TRUMPS {
        all.push(call_bid(Variant::BazarBlot, KAPUT_BID, Some(trump)));
        all.push(auction_accepted(Variant::BazarBlot, KAPUT_BID, Some(trump)));
        for value in [1, 90, 160] {
            // A Bulgarian bid on a suit reads as the trump call listed below: list it once.
            if value < BULGARIAN_BID_LIMIT && trump.suit().is_some() {
                all.push(auction_accepted(Variant::Contree, value, Some(trump)));
                continue;
            }
            all.push(call_bid(Variant::Contree, value, Some(trump)));
            all.push(auction_accepted(Variant::Contree, value, Some(trump)));
        }
    }
    for trump in &TRUMPS[..4] {
        all.push(call_trump(Some(*trump)));
        all.push(auction_choose_trump(trump.suit().expect("a suit")));
    }
    for variant in [
        Variant::Contree,
        Variant::Classic,
        Variant::Bulgarian,
        Variant::Klaberjass,
        Variant::BazarBlot,
        Variant::Pilotta,
    ] {
        all.push(auction_dealt(variant));
        all.push(auction_redealt(variant));
    }
    // A Bela auction is never redealt: only its first line is a message of its own.
    all.push(auction_dealt(Variant::Bela));
    all.push(auction_dealt(Variant::Klaverjas));
    all.push(auction_dealt(Variant::Schieber));
    all.push(auction_dealt(Variant::Coiffeur));
    all.push(auction_dealt(Variant::Differenzler));
    all.push(call_prediction(40));
    all.push(leaver_wait(5));
    for trump in &TRUMPS[..4] {
        all.push(auction_trump_card(trump.suit().expect("a suit")));
    }
    for name in ["You", "Chloe"] {
        all.push(auction_deciding(name));
        all.push(auction_coinche(name));
        all.push(auction_contra(name));
        all.push(auction_recontra(name));
        all.push(declared_belote(name));
        all.push(declared_rebelote(name));
        all.push(declared_pilotta(name));
        all.push(declared_repilotta(name));
        all.push(declared_stoeck(name));
        all.push(auction_schieben(name));
        all.push(auction_predicts(name, 40));
        for trump in [
            Trump::Spades,
            Trump::Hearts,
            Trump::NoTrumps,
            Trump::BottomUp,
        ] {
            all.push(auction_chooses(name, Some(trump)));
        }
        // The two jokers say the same: the first stands for both.
        // The call names the play alone.
        if name == "You" {
            for play in [
                CoiffeurPlay::Suit {
                    suit: beelot_game::Suit::Hearts,
                },
                CoiffeurPlay::Obenabe,
                CoiffeurPlay::Undenufe,
                CoiffeurPlay::Slalom {
                    first: Order::TopDown,
                },
                CoiffeurPlay::Slalom {
                    first: Order::BottomUp,
                },
                CoiffeurPlay::Gustav {
                    first: Order::TopDown,
                },
                CoiffeurPlay::Gustav {
                    first: Order::BottomUp,
                },
            ] {
                all.push(call_coiffeur(play));
            }
        }
        for cell in &CoiffeurCell::ALL[..9] {
            let cell = *cell;
            for play in [
                CoiffeurPlay::Suit {
                    suit: beelot_game::Suit::Hearts,
                },
                CoiffeurPlay::Obenabe,
                CoiffeurPlay::Undenufe,
                CoiffeurPlay::Slalom {
                    first: Order::TopDown,
                },
                CoiffeurPlay::Slalom {
                    first: Order::BottomUp,
                },
                CoiffeurPlay::Gustav {
                    first: Order::TopDown,
                },
                CoiffeurPlay::Gustav {
                    first: Order::BottomUp,
                },
            ] {
                let choice = CoiffeurChoice { cell, play };
                if choice.fits() {
                    all.push(auction_chooses_coiffeur(name, choice));
                }
            }
        }
        for trump in TRUMPS {
            for value in [1, 90, 160] {
                all.push(auction_bid(Variant::Contree, name, value, Some(trump)));
            }
            all.push(auction_bid(
                Variant::BazarBlot,
                name,
                KAPUT_BID,
                Some(trump),
            ));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// Only this module makes messages (the constructors are private), and every code it makes is listed, so the
    /// frontend tests know every code the server can send.
    #[test]
    fn the_catalogue_lists_every_code_the_module_can_make() {
        let listed: BTreeSet<&str> = catalogue().iter().map(|message| message.code).collect();
        let source = include_str!("messages.rs");
        let mut found = 0;
        for constructor in ["Message::with(", "Message::fixed("] {
            for part in source.split(constructor).skip(1) {
                let Some(rest) = part.trim_start().strip_prefix('"') else {
                    continue;
                };
                let code = &rest[..rest.find('"').unwrap_or(0)];
                if code.is_empty() || !code.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
                    continue;
                }
                found += 1;
                assert!(listed.contains(code), "{code} is not in the catalogue");
            }
        }
        assert!(found >= 15, "the scan finds the constructors");
    }

    #[test]
    fn the_codes_of_the_fixed_messages_are_listed_once() {
        let mut seen = BTreeSet::new();
        for message in fixed_messages() {
            assert!(
                seen.insert(message.code),
                "{} is defined twice",
                message.code
            );
        }
    }
}
