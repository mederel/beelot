//! The auction before a round: Classic accept-or-pass on an upturned card, Contrée bidding, Bazar Blot's bazar.

use serde::{Deserialize, Serialize};

use crate::board::{
    BazarContract, CoiffeurContract, DifferenzlerContract, GameBoard, PilottaContract,
    SchieberContract,
};
use crate::card::{
    Card, ClassicRules, Direction, KlaverjasRules, PilottaRules, Rank, SchieberRules, Seat, Suit,
    Team, Trump, Variant,
};
use crate::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurSlate};
use crate::deck::{Deck, Gathering};
use crate::differenzler;
use crate::error::GameError;
use crate::rng::RandomSource;

/// The rank of a Bulgarian game in the auction: clubs < diamonds < hearts < spades < no trumps < all trumps (US-215).
pub fn bulgarian_rank(trump: Trump) -> i32 {
    match trump {
        Trump::Clubs => 1,
        Trump::Diamonds => 2,
        Trump::Hearts => 3,
        Trump::Spades => 4,
        Trump::NoTrumps => 5,
        Trump::AllTrumps => 6,
        Trump::BottomUp => 0,
    }
}

/// Serializes `Option<Seat>` as the seat, or `-1` for `None`.
mod minus_one_none {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::card::Seat;

    pub fn serialize<S: Serializer>(
        value: &Option<Seat>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(seat) => (*seat as i64).serialize(serializer),
            None => (-1_i64).serialize(serializer),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Seat>, D::Error> {
        let value = i64::deserialize(deserializer)?;
        Ok(usize::try_from(value).ok())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CallType {
    Pass,
    Bid,
    Trump,
    Coinche,
    /// Bazar Blot (US-216): the bidding team answers a contra (a `Coinche`).
    Recontra,
    /// Differenzler (US-222): the card points a player expects to take, in `value`.
    Predict,
}

/// A call made from the given seat; `value` is set for a bid, `trump` for a bid or a chosen trump.
/// The fixtures recorded before US-063 name the trump `suit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeatCall {
    pub seat: Seat,
    #[serde(rename = "type")]
    pub r#type: CallType,
    pub value: i32,
    #[serde(rename = "suit", alias = "trump")]
    pub trump: Option<Trump>,
}

fn four() -> usize {
    4
}

fn is_four(players: &usize) -> bool {
    *players == 4
}

/// A seat's view of the auction, for bots. `highest_bidder_seat` is `-1` in JSON before the first bid.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuctionView {
    pub seat: Seat,
    pub hand: Vec<Card>,
    pub upturned_card: Option<Card>,
    pub round: i32,
    pub variant: Variant,
    pub dealer_index: Seat,
    pub auction: Vec<SeatCall>,
    pub highest_bid: i32,
    pub highest_bid_suit: Option<Trump>,
    #[serde(with = "minus_one_none")]
    pub highest_bidder_seat: Option<Seat>,
    pub coinche_allowed: bool,
    /// Bazar Blot: this seat may answer the contra with a recontra (US-216).
    #[serde(default)]
    pub recontra_allowed: bool,
    /// Pilotta: how far the double has climbed, 0 to 4 (US-217).
    #[serde(default)]
    pub doublings: u8,
    pub announcements: bool,
    /// Whether bids may name all trumps or no trumps (US-063); off in fixtures recorded before.
    #[serde(default)]
    pub all_trumps: bool,
    /// Schieber: forehand pushed the choice of the trump to this seat's team (US-220).
    #[serde(default)]
    pub pushed: bool,
    /// Schieber: whether the contracts multiply the scores, which the bots weigh when choosing.
    #[serde(default)]
    pub schieber_rules: SchieberRules,
    /// Coiffeur (US-221): the cells this seat's team has still to play; empty in the other variants.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub coiffeur_open: Vec<CoiffeurCell>,
    /// How many seats play the deal.
    #[serde(default = "four", skip_serializing_if = "is_four")]
    pub players: usize,
    /// Differenzler (US-222): the predictions made so far, by seat; empty in the other variants.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub predictions: Vec<Option<u16>>,
    /// Moroccan Belote's "الفورص" (US-225): the upturned card is a jack and this seat, the first
    /// bidder, must take it; false in fixtures recorded before.
    #[serde(default)]
    pub forced_take: bool,
}

impl AuctionView {
    /// Whether this player's partner holds the highest bid.
    pub fn partner_holds_contract(&self) -> bool {
        self.highest_bidder_seat
            .is_some_and(|bidder| bidder != self.seat && bidder % 2 == self.seat % 2)
    }

    /// Whether this player has already made a contract bid in this auction.
    pub fn has_bid(&self) -> bool {
        self.auction
            .iter()
            .any(|call| call.seat == self.seat && call.r#type == CallType::Bid)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuctionDecision {
    Pass,
    /// A Contrée bid in a suit, all trumps or no trumps.
    Bid {
        value: i32,
        #[serde(rename = "suit")]
        trump: Trump,
    },
    Coinche,
    Trump {
        suit: Suit,
    },
    Recontra,
    /// Schieber (US-220): the trump suit, Obenabe (no trumps) or Undenufe (bottom up).
    Choose {
        #[serde(rename = "suit")]
        trump: Trump,
    },
    /// Coiffeur (US-221): a cell of the team's slate and what is played in it.
    ChooseCoiffeur {
        choice: CoiffeurChoice,
    },
    /// Differenzler (US-222): the card points the seat expects to take.
    Predict {
        points: u16,
    },
}

/// How the cards of a deal came to the players, without showing any card (US-085): how the deck
/// was put together (with the trick piles' sizes and which went on top), who dealt, who cut and how
/// many cards they lifted, and the packets dealt in order. Seats are numbered in play order from 0.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DealSummary {
    pub gathering: Gathering,
    pub north_south_pile: usize,
    pub east_west_pile: usize,
    pub north_south_on_top: bool,
    pub dealer_seat: Seat,
    pub cutter_seat: Seat,
    pub cut_lifted: usize,
    pub packets: Vec<DealPacket>,
}

/// A packet of cards dealt face down to the given seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealPacket {
    pub seat: Seat,
    pub cards: usize,
}

pub struct BiddingState {
    variant: Variant,
    /// How many seats play this deal.
    seats: usize,
    rng: Box<dyn RandomSource + Send>,
    deals: u32,
    hands: [Vec<Card>; 4],
    remaining_deck: Vec<Card>,
    upturned_card: Option<Card>,
    deal_summary: Option<DealSummary>,
    dealer: Seat,
    active: Seat,
    round: i32,
    consecutive_passes: usize,
    highest_bid: i32,
    highest_bidder: Option<Seat>,
    highest_bid_suit: Option<Trump>,
    coinched: bool,
    /// Bazar Blot: a recontra answered the contra.
    recontra: bool,
    /// Bazar Blot and Pilotta: how many of the answering team passed after the contra or the latest step of the double.
    passes_after_contra: usize,
    /// Pilotta: how far the double climbed, 0 to 4 (US-217).
    doublings: u8,
    pilotta_rules: PilottaRules,
    completed_board: Option<GameBoard>,
    auction: Vec<SeatCall>,
    announcements: bool,
    all_trumps: bool,
    klaverjas_rules: KlaverjasRules,
    /// Schieber: forehand pushed the choice to their partner (US-220).
    pushed: bool,
    schieber_rules: SchieberRules,
    /// Coiffeur: both teams' slates, which say what each may still choose (US-221).
    coiffeur_slate: CoiffeurSlate,
    /// Differenzler (US-222): each seat's prediction, once made.
    predictions: [Option<u16>; 4],
    /// The rule options of a Classic table (US-225): direction, capot, belote, forced jack.
    classic_rules: ClassicRules,
}

impl std::fmt::Debug for BiddingState {
    /// Leaves out the random source.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BiddingState")
            .field("variant", &self.variant)
            .field("seats", &self.seats)
            .field("deals", &self.deals)
            .field("hands", &self.hands)
            .field("remaining_deck", &self.remaining_deck)
            .field("upturned_card", &self.upturned_card)
            .field("deal_summary", &self.deal_summary)
            .field("dealer", &self.dealer)
            .field("active", &self.active)
            .field("round", &self.round)
            .field("consecutive_passes", &self.consecutive_passes)
            .field("highest_bid", &self.highest_bid)
            .field("highest_bidder", &self.highest_bidder)
            .field("highest_bid_suit", &self.highest_bid_suit)
            .field("coinched", &self.coinched)
            .field("recontra", &self.recontra)
            .field("passes_after_contra", &self.passes_after_contra)
            .field("doublings", &self.doublings)
            .field("pilotta_rules", &self.pilotta_rules)
            .field("completed_board", &self.completed_board)
            .field("auction", &self.auction)
            .field("announcements", &self.announcements)
            .field("all_trumps", &self.all_trumps)
            .field("klaverjas_rules", &self.klaverjas_rules)
            .field("pushed", &self.pushed)
            .field("schieber_rules", &self.schieber_rules)
            .field("coiffeur_slate", &self.coiffeur_slate)
            .field("predictions", &self.predictions)
            .field("classic_rules", &self.classic_rules)
            .finish_non_exhaustive()
    }
}

impl BiddingState {
    /// The first deal of a match, from a shuffled deck: the same seeded generator gives the same
    /// deals. The seat to the dealer's left speaks first and leads the first trick.
    pub fn new(variant: Variant, dealer: Seat, rng: Box<dyn RandomSource + Send>) -> Self {
        Self::dealt_from(variant, dealer, rng, None)
    }

    /// Deals from the given deck, gathered from the previous deal (US-085): the player before the
    /// dealer cuts it at a random point, then the dealer deals. Without a deck, a shuffled one is
    /// dealt, for the first deal of a match.
    pub fn dealt_from(
        variant: Variant,
        dealer: Seat,
        rng: Box<dyn RandomSource + Send>,
        deck: Option<Deck>,
    ) -> Self {
        Self::dealt_from_with_rules(variant, dealer, rng, deck, ClassicRules::default())
    }

    /// [`dealt_from`] under the given Classic rule options (US-225): the options are set before
    /// the cards are dealt, so the cut, the packets and forehand follow them.
    pub fn dealt_from_with_rules(
        variant: Variant,
        dealer: Seat,
        rng: Box<dyn RandomSource + Send>,
        deck: Option<Deck>,
        classic_rules: ClassicRules,
    ) -> Self {
        Self::dealt_to(
            variant,
            variant.seat_count(),
            dealer,
            rng,
            deck,
            classic_rules,
        )
    }

    /// A Differenzler deal (US-222) at a table of three or four players.
    ///
    /// # Panics
    ///
    /// When `players` is neither 3 nor 4.
    pub fn differenzler(
        dealer: Seat,
        rng: Box<dyn RandomSource + Send>,
        deck: Option<Deck>,
        players: usize,
    ) -> Self {
        assert!(
            (3..=4).contains(&players),
            "Differenzler seats three or four players."
        );
        Self::dealt_to(
            Variant::Differenzler,
            players,
            dealer,
            rng,
            deck,
            ClassicRules::default(),
        )
    }

    /// [`BiddingState::dealt_from`] at a table of `seats` players.
    fn dealt_to(
        variant: Variant,
        seats: usize,
        dealer: Seat,
        rng: Box<dyn RandomSource + Send>,
        deck: Option<Deck>,
        classic_rules: ClassicRules,
    ) -> Self {
        let mut state = BiddingState {
            variant,
            seats,
            rng,
            deals: 0,
            hands: Default::default(),
            remaining_deck: Vec::new(),
            upturned_card: None,
            deal_summary: None,
            dealer: dealer % seats,
            active: 0,
            round: 1,
            consecutive_passes: 0,
            highest_bid: 0,
            highest_bidder: None,
            highest_bid_suit: None,
            coinched: false,
            recontra: false,
            passes_after_contra: 0,
            doublings: 0,
            pilotta_rules: PilottaRules::default(),
            completed_board: None,
            auction: Vec::new(),
            announcements: false,
            all_trumps: false,
            klaverjas_rules: KlaverjasRules::default(),
            pushed: false,
            schieber_rules: SchieberRules::default(),
            coiffeur_slate: CoiffeurSlate::default(),
            predictions: [None; 4],
            classic_rules,
        };
        let deck =
            deck.unwrap_or_else(|| Deck::shuffled_kind(variant.deck_kind(), &mut *state.rng));
        state.deal(deck);
        state
    }

    /// A classic deal whose auction is already over: the given hands, played with `trump` taken by `declarer`. Nothing
    /// is dealt, shuffled or cut, so the same arguments always give the same round (a tutorial's lessons, US-199).
    pub fn preset(
        dealer: Seat,
        hands: [Vec<Card>; 4],
        trump: Suit,
        declarer: Seat,
        rng: Box<dyn RandomSource + Send>,
    ) -> Self {
        let board = GameBoard::from_bidding(hands.clone(), trump, declarer, dealer, false);
        Self {
            variant: Variant::Classic,
            seats: 4,
            rng,
            deals: 1,
            hands,
            remaining_deck: Vec::new(),
            upturned_card: None,
            deal_summary: Some(DealSummary {
                gathering: crate::deck::Gathering::Shuffled,
                north_south_pile: 0,
                east_west_pile: 0,
                north_south_on_top: false,
                dealer_seat: dealer % 4,
                cutter_seat: (dealer + 3) % 4,
                cut_lifted: 0,
                packets: Vec::new(),
            }),
            dealer: dealer % 4,
            active: (dealer + 1) % 4,
            round: 1,
            consecutive_passes: 0,
            highest_bid: 0,
            highest_bidder: Some(declarer),
            highest_bid_suit: Some(trump.into()),
            coinched: false,
            recontra: false,
            passes_after_contra: 0,
            doublings: 0,
            pilotta_rules: PilottaRules::default(),
            completed_board: Some(board),
            auction: Vec::new(),
            announcements: false,
            all_trumps: false,
            klaverjas_rules: KlaverjasRules::default(),
            pushed: false,
            schieber_rules: SchieberRules::default(),
            coiffeur_slate: CoiffeurSlate::default(),
            predictions: [None; 4],
            classic_rules: ClassicRules::default(),
        }
    }

    /// Whether the board of this deal lets players declare announcements; off unless set.
    pub fn with_announcements(mut self, on: bool) -> Self {
        self.announcements = on;
        self
    }

    pub fn announcements(&self) -> bool {
        self.announcements
    }

    /// Whether Contrée bids may name all trumps or no trumps (US-063); off unless set.
    pub fn with_all_trumps(mut self, on: bool) -> Self {
        self.all_trumps = on;
        self
    }

    pub fn all_trumps(&self) -> bool {
        self.all_trumps
    }

    /// The rule set a Klaverjas deal is played by (US-214); Amsterdams unless set.
    pub fn with_klaverjas_rules(mut self, rules: KlaverjasRules) -> Self {
        self.klaverjas_rules = rules;
        self
    }

    pub fn klaverjas_rules(&self) -> KlaverjasRules {
        self.klaverjas_rules
    }

    /// The rule set a Pilotta deal is played by (US-217): how far the double may climb; Pilotta unless set.
    pub fn with_pilotta_rules(mut self, rules: PilottaRules) -> Self {
        self.pilotta_rules = rules;
        self
    }

    pub fn pilotta_rules(&self) -> PilottaRules {
        self.pilotta_rules
    }

    /// The rule set a Schieber deal is played by (US-220): with multipliers unless set.
    pub fn with_schieber_rules(mut self, rules: SchieberRules) -> Self {
        self.schieber_rules = rules;
        self
    }

    /// The slates a Coiffeur deal is chosen from (US-221): forehand chooses, or the next seat when forehand's team has
    /// filled its slate.
    pub fn with_coiffeur_slate(mut self, slate: CoiffeurSlate) -> Self {
        self.coiffeur_slate = slate;
        if self.auction.is_empty() {
            self.active = self.coiffeur_chooser();
        }
        self
    }

    /// The seat that chooses a Coiffeur deal's cell, before any push.
    fn coiffeur_chooser(&self) -> Seat {
        let forehand = self.first_bidder();
        if self.variant == Variant::Coiffeur && self.coiffeur_slate.is_full(Team::of(forehand)) {
            (forehand + 1) % 4
        } else {
            forehand
        }
    }

    pub fn schieber_rules(&self) -> SchieberRules {
        self.schieber_rules
    }

    /// The rule options a Classic table is played by (US-225); the default (classic) rules unless
    /// set. When the auction has not started yet, forehand follows the new direction.
    pub fn with_classic_rules(mut self, rules: ClassicRules) -> Self {
        self.classic_rules = rules;
        if self.auction.is_empty() && self.round == 1 && self.completed_board.is_none() {
            self.active = self.first_bidder();
        }
        self
    }

    pub fn classic_rules(&self) -> ClassicRules {
        self.classic_rules
    }

    /// The direction the seats are played in: the Classic table's (US-225), clockwise for every
    /// other variant.
    fn direction(&self) -> Direction {
        if self.variant == Variant::Classic {
            self.classic_rules.direction
        } else {
            Direction::Clockwise
        }
    }

    /// Schieber: whether forehand pushed the choice of the trump to their partner.
    pub fn pushed(&self) -> bool {
        self.pushed
    }

    /// The player after the dealer: they speak first and lead the first trick. In Schieber, the holder of the 7 of
    /// clubs (Rosen) on a match's first deal.
    pub fn forehand(&self) -> Seat {
        self.first_bidder()
    }

    /// Pilotta: how far the double has climbed, 0 to 4.
    pub fn doublings(&self) -> u8 {
        self.doublings
    }

    /// Whether the variant's auction lets the defence double and the teams answer in turn: Bazar Blot and Pilotta.
    fn answers_contra(&self) -> bool {
        matches!(self.variant, Variant::BazarBlot | Variant::Pilotta)
    }

    pub fn pass(&mut self, seat: Seat) -> Result<(), GameError> {
        self.require_active(seat)?;
        if self.variant.chooses_by_push() {
            return self.schieben(seat);
        }
        if self.variant == Variant::Differenzler {
            return Err(GameError::InvalidBid);
        }
        if self.names_trump() && seat == self.dealer {
            return Err(GameError::DealerMustChooseTrump);
        }
        // Moroccan Belote's "الفورص" (US-225): an upturned jack forces the first player to take it.
        if self.variant == Variant::Classic
            && self.classic_rules.forced_jack
            && self.round == 1
            && seat == self.first_bidder()
            && self
                .upturned_card
                .is_some_and(|card| card.rank == Rank::Jack)
        {
            return Err(GameError::ForcedTake);
        }
        if self.answers_contra() && self.coinched {
            self.record_call(seat, CallType::Pass, 0, None);
            self.pass_after_contra();
            return Ok(());
        }
        self.record_call(seat, CallType::Pass, 0, None);
        if self.names_trump() {
            self.active = (self.active + 1) % 4;
            return Ok(());
        }
        if !matches!(self.variant, Variant::Classic | Variant::Klaberjass) {
            self.pass_contree();
            return Ok(());
        }
        self.consecutive_passes += 1;
        self.active = self.direction().next(self.active, self.seats());
        if self.consecutive_passes != self.seats() {
            return Ok(());
        }
        if self.round == 1 {
            self.round = 2;
            self.consecutive_passes = 0;
            self.active = self.first_bidder();
            return Ok(());
        }
        self.redeal();
        Ok(())
    }

    pub fn choose_trump(&mut self, seat: Seat, trump: Suit) -> Result<(), GameError> {
        if self.variant == Variant::Bela {
            return self.name_bela_trump(seat, trump);
        }
        if self.variant == Variant::Klaverjas {
            return self.name_klaverjas_trump(seat, trump);
        }
        if !matches!(self.variant, Variant::Classic | Variant::Klaberjass) {
            return Err(GameError::TrumpChoiceOnlyInClassic);
        }
        self.require_active(seat)?;
        let upturned = self
            .upturned_card
            .expect("Classic deals an upturned card")
            .suit;
        if self.round == 1 && trump != upturned {
            return Err(GameError::MustTakeUpturnedSuit);
        }
        if self.round == 2 && trump == upturned {
            return Err(GameError::MustChooseAnotherSuit);
        }
        self.record_call(seat, CallType::Trump, 0, Some(trump.into()));
        let mut hands = self.hands.clone();
        if self.variant == Variant::Klaberjass {
            // Three more cards each, the non-dealer first; the turned-up card goes back to the
            // talon (US-219).
            let mut dealt = self.dealer;
            for _ in 0..self.seats() {
                dealt = self.direction().next(dealt, self.seats());
                hands[dealt].extend(self.remaining_deck.drain(..3));
            }
            self.completed_board = Some(GameBoard::from_klaberjass(
                hands,
                trump,
                self.active,
                self.dealer,
            ));
            return Ok(());
        }
        // The taker picks up the upturned card; the dealer then deals the rest in play order,
        // from the player after them.
        hands[seat].push(self.upturned_card.expect("Classic deals an upturned card"));
        let mut dealt = self.dealer;
        for _ in 0..4 {
            dealt = self.direction().next(dealt, 4);
            let extra = if dealt == self.active { 2 } else { 3 };
            hands[dealt].extend(self.remaining_deck.drain(..extra));
        }
        self.completed_board = Some(
            GameBoard::from_bidding(hands, trump, self.active, self.dealer, self.announcements)
                .with_classic_rules(self.classic_rules)
                .with_auction(self.auction.clone()),
        );
        Ok(())
    }

    /// Bela: the seat names the trump suit; the dealer then deals two more cards to each player.
    fn name_bela_trump(&mut self, seat: Seat, trump: Suit) -> Result<(), GameError> {
        self.require_active(seat)?;
        self.record_call(seat, CallType::Trump, 0, Some(trump.into()));
        let mut hands = self.hands.clone();
        for offset in 1..=4 {
            let dealt = (self.dealer + offset) % 4;
            hands[dealt].extend(self.remaining_deck.drain(..2));
        }
        self.completed_board = Some(
            GameBoard::from_bela(hands, trump, seat, self.dealer)
                .with_auction(self.auction.clone()),
        );
        Ok(())
    }

    /// Klaverjas: the seat plays, naming the trump suit; every card has already been dealt.
    fn name_klaverjas_trump(&mut self, seat: Seat, trump: Suit) -> Result<(), GameError> {
        self.require_active(seat)?;
        self.record_call(seat, CallType::Trump, 0, Some(trump.into()));
        self.completed_board = Some(
            GameBoard::from_klaverjas(
                self.hands.clone(),
                trump,
                seat,
                self.dealer,
                self.klaverjas_rules,
            )
            .with_auction(self.auction.clone()),
        );
        Ok(())
    }

    /// Whether the auction is one round in which each seat names the trump suit or passes, the
    /// dealer being unable to pass: Bela and Klaverjas.
    fn names_trump(&self) -> bool {
        matches!(self.variant, Variant::Bela | Variant::Klaverjas)
    }

    /// A Contrée bid. It must be higher than the highest bid; a contract of all trumps or no trumps
    /// at the same value does not overcall a suit (FFB §4.1 b).
    pub fn bid(&mut self, seat: Seat, value: i32, trump: Trump) -> Result<(), GameError> {
        if self.variant == Variant::Bulgarian {
            return self.bid_bulgarian(seat, value, trump);
        }
        if self.variant == Variant::BazarBlot {
            return self.bid_bazar(seat, value, trump);
        }
        if self.variant == Variant::Pilotta {
            return self.bid_pilotta(seat, value, trump);
        }
        self.require_contree()?;
        self.require_active(seat)?;
        if !self.all_trumps && !trump.suit_contract() {
            return Err(GameError::AllTrumpsNotPlayed);
        }
        if !(80..=160).contains(&value) || value % 10 != 0 {
            return Err(GameError::InvalidBid);
        }
        if value <= self.highest_bid {
            return Err(GameError::BidTooLow);
        }
        self.highest_bid = value;
        self.highest_bid_suit = Some(trump);
        self.highest_bidder = Some(self.active);
        self.record_call(seat, CallType::Bid, value, Some(trump));
        self.consecutive_passes = 0;
        self.active = (self.active + 1) % 4;
        Ok(())
    }

    /// A Bulgarian bid (US-215): the game's rank, clubs 1 to all trumps 6, must beat the last bid.
    fn bid_bulgarian(&mut self, seat: Seat, value: i32, trump: Trump) -> Result<(), GameError> {
        self.require_active(seat)?;
        if value != bulgarian_rank(trump) {
            return Err(GameError::InvalidBid);
        }
        if value <= self.highest_bid {
            return Err(GameError::BidTooLow);
        }
        self.highest_bid = value;
        self.highest_bid_suit = Some(trump);
        self.highest_bidder = Some(self.active);
        self.record_call(seat, CallType::Bid, value, Some(trump));
        self.consecutive_passes = 0;
        self.active = (self.active + 1) % 4;
        Ok(())
    }

    /// A Bazar Blot bid (US-216): 8 to 24, or 25 for kaput, in a suit or no trumps, with a higher number than the last;
    /// nothing is bid after a contra.
    fn bid_bazar(&mut self, seat: Seat, value: i32, trump: Trump) -> Result<(), GameError> {
        self.require_active(seat)?;
        if self.coinched {
            return Err(GameError::BiddingClosed);
        }
        let contract = trump.suit_contract() || trump == Trump::NoTrumps;
        if !contract || !(8..=crate::scoring::KAPUT_BID).contains(&value) {
            return Err(GameError::InvalidBid);
        }
        if value <= self.highest_bid {
            return Err(GameError::BidTooLow);
        }
        self.highest_bid = value;
        self.highest_bid_suit = Some(trump);
        self.highest_bidder = Some(self.active);
        self.record_call(seat, CallType::Bid, value, Some(trump));
        self.consecutive_passes = 0;
        self.active = (self.active + 1) % 4;
        Ok(())
    }

    /// A Pilotta bid (US-217): 8 to 25 tens in a suit, with a higher number than the last; nothing is bid after a double.
    fn bid_pilotta(&mut self, seat: Seat, value: i32, trump: Trump) -> Result<(), GameError> {
        self.require_active(seat)?;
        if self.coinched {
            return Err(GameError::BiddingClosed);
        }
        if !trump.suit_contract() || !(8..=crate::scoring::PILOTTA_MAX_BID).contains(&value) {
            return Err(GameError::InvalidBid);
        }
        if value <= self.highest_bid {
            return Err(GameError::BidTooLow);
        }
        self.highest_bid = value;
        self.highest_bid_suit = Some(trump);
        self.highest_bidder = Some(self.active);
        self.record_call(seat, CallType::Bid, value, Some(trump));
        self.consecutive_passes = 0;
        self.active = (self.active + 1) % 4;
        Ok(())
    }

    /// Contrée's coinche, which ends the auction; Bazar Blot's contra, after which the bidding team may answer recontra.
    pub fn coinche(&mut self, seat: Seat) -> Result<(), GameError> {
        if !self.answers_contra() {
            self.require_contree()?;
        }
        self.require_active(seat)?;
        if !self.can_coinche(seat) {
            return Err(GameError::CoincheNotAllowed);
        }
        self.coinched = true;
        // Pilotta's calls of the double hold their step (US-217).
        if self.variant == Variant::Pilotta {
            self.doublings = 1;
        }
        self.record_call(seat, CallType::Coinche, i32::from(self.doublings), None);
        if self.answers_contra() {
            self.passes_after_contra = 0;
            self.active = (self.active + 1) % 4;
        } else {
            self.complete_contree_auction();
        }
        Ok(())
    }

    /// Bazar Blot: a player of the bidding team answers the contra; the auction ends. Pilotta (US-217): the next step
    /// of the double, by the team whose turn it is to answer; the step that reaches the rule set's last ends the
    /// auction, and the other team answers any other.
    pub fn recontra(&mut self, seat: Seat) -> Result<(), GameError> {
        self.require_active(seat)?;
        if !self.can_recontra(seat) {
            return Err(GameError::RecontraNotAllowed);
        }
        self.recontra = true;
        if self.variant == Variant::Pilotta {
            self.doublings += 1;
        }
        self.record_call(seat, CallType::Recontra, i32::from(self.doublings), None);
        if self.variant == Variant::Pilotta && self.doublings < self.pilotta_rules.max_doublings() {
            self.passes_after_contra = 0;
            self.active = (self.active + 1) % 4;
            return Ok(());
        }
        self.complete_contree_auction();
        Ok(())
    }

    /// Bazar Blot and Pilotta: the answering team's players answer the contra in turn, the defender between them being skipped; two
    /// passes end the auction.
    fn pass_after_contra(&mut self) {
        self.passes_after_contra += 1;
        if self.passes_after_contra == 2 {
            self.complete_contree_auction();
        } else {
            self.active = (self.active + 2) % 4;
        }
    }

    /// Applies a bot's decision to the matching call.
    pub fn apply(&mut self, seat: Seat, decision: AuctionDecision) -> Result<(), GameError> {
        match decision {
            AuctionDecision::Pass => self.pass(seat),
            AuctionDecision::Bid { value, trump } => self.bid(seat, value, trump),
            AuctionDecision::Coinche => self.coinche(seat),
            AuctionDecision::Trump { suit } => self.choose_trump(seat, suit),
            AuctionDecision::Recontra => self.recontra(seat),
            AuctionDecision::Choose { trump } => self.choose(seat, trump),
            AuctionDecision::ChooseCoiffeur { choice } => self.choose_coiffeur(seat, choice),
            AuctionDecision::Predict { points } => self.predict(seat, points),
        }
    }

    /// Schieber (US-220): forehand pushes the choice of the trump to their partner, who must then choose.
    fn schieben(&mut self, seat: Seat) -> Result<(), GameError> {
        if self.pushed {
            return Err(GameError::MustChoose);
        }
        self.record_call(seat, CallType::Pass, 0, None);
        self.pushed = true;
        self.active = (seat + 2) % 4;
        Ok(())
    }

    /// Schieber (US-220): the seat chooses the trump suit, Obenabe or Undenufe; every card is already dealt and
    /// forehand leads.
    pub fn choose(&mut self, seat: Seat, trump: Trump) -> Result<(), GameError> {
        if self.variant != Variant::Schieber {
            return Err(GameError::TrumpChoiceOnlyInClassic);
        }
        self.require_active(seat)?;
        if trump == Trump::AllTrumps {
            return Err(GameError::InvalidBid);
        }
        self.record_call(seat, CallType::Trump, 0, Some(trump));
        self.completed_board = Some(GameBoard::from_schieber(
            self.hands.clone(),
            SchieberContract {
                trump,
                chooser: seat,
                pushed: self.pushed,
            },
            self.dealer,
            self.announcements,
            self.schieber_rules,
        ));
        Ok(())
    }

    /// Coiffeur (US-221): the seat chooses an open cell of its team's slate and what to play in it; forehand leads.
    pub fn choose_coiffeur(&mut self, seat: Seat, choice: CoiffeurChoice) -> Result<(), GameError> {
        if self.variant != Variant::Coiffeur {
            return Err(GameError::CoiffeurChoiceOnlyInCoiffeur);
        }
        self.require_active(seat)?;
        if !choice.fits() {
            return Err(GameError::PlayDoesNotFitCell);
        }
        if self
            .coiffeur_slate
            .score(Team::of(seat), choice.cell)
            .is_some()
        {
            return Err(GameError::CellFilled);
        }
        self.record_call(seat, CallType::Trump, 0, Some(choice.play.mode(0)));
        self.completed_board = Some(GameBoard::from_coiffeur(
            self.hands.clone(),
            CoiffeurContract {
                choice,
                chooser: seat,
                pushed: self.pushed,
            },
            self.dealer,
        ));
        Ok(())
    }

    /// Differenzler (US-222): the seat predicts the card points it will take; after the last prediction the board
    /// starts, trumps being the suit of the dealer's last card, and the player after the dealer leads.
    pub fn predict(&mut self, seat: Seat, points: u16) -> Result<(), GameError> {
        if self.variant != Variant::Differenzler {
            return Err(GameError::PredictionOnlyInDifferenzler);
        }
        self.require_active(seat)?;
        if points > differenzler::MAX_PREDICTION {
            return Err(GameError::PredictionTooHigh);
        }
        self.record_call(seat, CallType::Predict, points.into(), None);
        self.predictions[seat] = Some(points);
        self.active = (self.active + 1) % self.seats();
        if self.predictions[..self.seats()].iter().all(Option::is_some) {
            self.completed_board = Some(GameBoard::from_differenzler(
                self.hands.clone(),
                DifferenzlerContract {
                    trump_card: self.upturned_card.expect("the trump card is shown"),
                    predictions: self.predictions[..self.seats()]
                        .iter()
                        .flatten()
                        .copied()
                        .collect(),
                },
                self.dealer,
            ));
        }
        Ok(())
    }

    /// Differenzler: each seat's prediction, once made.
    pub fn predictions(&self) -> [Option<u16>; 4] {
        self.predictions
    }

    /// What the given seat can see when making a call: its own hand, the upturned card and the auction.
    pub fn auction_view(&self, seat: Seat) -> AuctionView {
        AuctionView {
            seat,
            hand: self.hands[seat].clone(),
            upturned_card: self.upturned_card,
            round: self.round,
            variant: self.variant,
            dealer_index: self.dealer,
            auction: self.auction.clone(),
            highest_bid: self.highest_bid,
            highest_bid_suit: self.highest_bid_suit,
            highest_bidder_seat: self.highest_bidder,
            coinche_allowed: self.can_coinche(seat),
            recontra_allowed: self.can_recontra(seat),
            doublings: self.doublings,
            announcements: self.announcements,
            all_trumps: self.all_trumps,
            pushed: self.pushed,
            schieber_rules: self.schieber_rules,
            coiffeur_open: if self.variant == Variant::Coiffeur {
                self.coiffeur_slate.open(Team::of(seat))
            } else {
                Vec::new()
            },
            players: self.seats(),
            predictions: if self.variant == Variant::Differenzler {
                self.predictions[..self.seats()].to_vec()
            } else {
                Vec::new()
            },
            forced_take: self.variant == Variant::Classic
                && self.classic_rules.forced_jack
                && self.round == 1
                && seat == self.first_bidder()
                && self
                    .upturned_card
                    .is_some_and(|card| card.rank == Rank::Jack),
        }
    }

    pub fn active_seat(&self) -> Seat {
        self.active
    }

    pub fn dealer(&self) -> Seat {
        self.dealer
    }

    /// How the cards of the current deal were dealt.
    pub fn deal_summary(&self) -> &DealSummary {
        self.deal_summary
            .as_ref()
            .expect("a bidding state has dealt")
    }

    /// How many times the cards have been dealt, counting redeals after everyone passed.
    pub fn deals(&self) -> u32 {
        self.deals
    }

    pub fn round(&self) -> i32 {
        self.round
    }

    pub fn hand(&self, seat: Seat) -> &[Card] {
        &self.hands[seat]
    }

    pub fn upturned_card(&self) -> Option<Card> {
        self.upturned_card
    }

    pub fn highest_bid(&self) -> i32 {
        self.highest_bid
    }

    pub fn highest_bid_suit(&self) -> Option<Trump> {
        self.highest_bid_suit
    }

    pub fn highest_bidder(&self) -> Option<Seat> {
        self.highest_bidder
    }

    pub fn auction(&self) -> &[SeatCall] {
        &self.auction
    }

    pub fn can_coinche(&self, seat: Seat) -> bool {
        let open = match self.variant {
            Variant::Contree => true,
            Variant::BazarBlot | Variant::Pilotta => !self.coinched,
            _ => false,
        };
        open && self.completed_board.is_none()
            && self.active == seat
            && self
                .highest_bidder
                .is_some_and(|bidder| seat % 2 != bidder % 2)
    }

    /// Bazar Blot: whether the seat, on the bidding team, may answer the contra now. Pilotta (US-217): whether the seat
    /// may say the next step of the double: the bidding team answers the double and the third step, the defence the
    /// redouble, up to the rule set's last step.
    pub fn can_recontra(&self, seat: Seat) -> bool {
        if self.variant == Variant::Pilotta {
            return self.coinched
                && self.doublings < self.pilotta_rules.max_doublings()
                && self.completed_board.is_none()
                && self.active == seat
                && self
                    .highest_bidder
                    .is_some_and(|bidder| (seat % 2 == bidder % 2) == (self.doublings % 2 == 1));
        }
        self.variant == Variant::BazarBlot
            && self.coinched
            && !self.recontra
            && self.completed_board.is_none()
            && self.active == seat
            && self
                .highest_bidder
                .is_some_and(|bidder| seat % 2 == bidder % 2)
    }

    /// Whether an opponent said contra (or coinche).
    pub fn coinched(&self) -> bool {
        self.coinched
    }

    pub fn completed_board(&self) -> Option<&GameBoard> {
        self.completed_board.as_ref()
    }

    pub fn into_board(self) -> Option<GameBoard> {
        self.completed_board
    }

    fn record_call(&mut self, seat: Seat, call: CallType, value: i32, trump: Option<Trump>) {
        self.auction.push(SeatCall {
            seat,
            r#type: call,
            value,
            trump,
        });
    }

    /// How many seats play this deal.
    pub fn seats(&self) -> usize {
        self.seats
    }

    fn first_bidder(&self) -> Seat {
        self.direction().next(self.dealer, self.seats())
    }

    /// After everyone passed, the dealer gathers the hands without a shuffle, in play order from
    /// the player after them, each hand in the order it was dealt, then the upturned card and the
    /// rest of the deck. The deal passes to the next player in play order.
    fn redeal(&mut self) {
        let mut gathered = Vec::with_capacity(self.variant.deck_kind().size());
        let mut seat = self.dealer;
        for _ in 0..self.seats() {
            seat = self.direction().next(seat, self.seats());
            gathered.extend_from_slice(&self.hands[seat]);
        }
        gathered.extend(self.upturned_card);
        gathered.append(&mut self.remaining_deck);
        self.dealer = self.direction().next(self.dealer, self.seats());
        self.deal(Deck::gathered_hands(gathered));
    }

    /// The player before the dealer cuts, then the dealer deals packets of 3 then 2 cards (then 3
    /// more in Contrée and Klaverjas; 3 then 3 in Bela, which deals 2 more once trumps are named) to each player, from
    /// the player after them; in classic Belote the next card is turned up.
    fn deal(&mut self, deck: Deck) {
        // The player before the dealer in play order cuts (US-225: the other side when the
        // table plays counter-clockwise).
        let cutter = self.direction().prev(self.dealer, self.seats());
        let cut = deck.cut(&mut *self.rng);
        let mut cards = cut.cards.into_iter();
        self.deals += 1;
        self.hands = Default::default();
        let sizes: &[usize] = match self.variant {
            Variant::Contree
            | Variant::Bulgarian
            | Variant::Klaverjas
            | Variant::BazarBlot
            | Variant::Pilotta => &[3, 2, 3],
            Variant::Bela | Variant::Klaberjass => &[3, 3],
            Variant::Schieber | Variant::Coiffeur => &[3, 3, 3],
            Variant::Classic => &[3, 2],
            // The whole deck in threes: 12 cards each for three players (US-222).
            Variant::Differenzler if self.seats() == 3 => &[3, 3, 3, 3],
            Variant::Differenzler => &[3, 3, 3],
        };
        let mut packets = Vec::with_capacity(sizes.len() * self.seats());
        for &size in sizes {
            let mut seat = self.dealer;
            for _ in 0..self.seats() {
                seat = self.direction().next(seat, self.seats());
                self.hands[seat].extend(cards.by_ref().take(size));
                packets.push(DealPacket { seat, cards: size });
            }
        }
        self.upturned_card = if matches!(self.variant, Variant::Classic | Variant::Klaberjass) {
            cards.next()
        } else if self.variant == Variant::Differenzler {
            // The deck's bottom card: the dealer's last one, which stays in their hand.
            self.hands[self.dealer].last().copied()
        } else {
            None
        };
        self.remaining_deck = cards.collect();
        self.deal_summary = Some(DealSummary {
            gathering: deck.gathering(),
            north_south_pile: deck.north_south_pile(),
            east_west_pile: deck.east_west_pile(),
            north_south_on_top: deck.north_south_on_top(),
            dealer_seat: self.dealer,
            cutter_seat: cutter,
            cut_lifted: cut.lifted,
            packets,
        });
        if self.variant.chooses_by_push() && deck.gathering() == Gathering::Shuffled {
            // A match's first deal: the holder of the 7 of clubs (Rosen) is forehand, and deals the next one.
            let seven_of_clubs = Card::new(Rank::Seven, Suit::Clubs);
            let holder = (0..4)
                .find(|&seat| self.hands[seat].contains(&seven_of_clubs))
                .expect("the 7 of clubs is dealt");
            self.dealer = (holder + 3) % 4;
        }
        self.active = self.coiffeur_chooser();
        self.pushed = false;
        self.round = 1;
        self.consecutive_passes = 0;
        self.highest_bid = 0;
        self.highest_bidder = None;
        self.highest_bid_suit = None;
        self.coinched = false;
        self.recontra = false;
        self.passes_after_contra = 0;
        self.doublings = 0;
        self.predictions = [None; 4];
        self.completed_board = None;
        self.auction.clear();
    }

    fn pass_contree(&mut self) {
        self.consecutive_passes += 1;
        if self.highest_bidder.is_some() && self.consecutive_passes == 3 {
            self.complete_contree_auction();
            return;
        }
        self.active = (self.active + 1) % 4;
        if self.highest_bidder.is_none() && self.consecutive_passes == 4 {
            self.redeal();
        }
    }

    fn complete_contree_auction(&mut self) {
        self.build_contree_board();
        if let Some(board) = self.completed_board.take() {
            self.completed_board = Some(board.with_auction(self.auction.clone()));
        }
    }

    fn build_contree_board(&mut self) {
        let (Some(trump), Some(declarer)) = (self.highest_bid_suit, self.highest_bidder) else {
            return;
        };
        if self.variant == Variant::BazarBlot {
            self.completed_board = Some(GameBoard::from_bazar_blot(
                self.hands.clone(),
                BazarContract {
                    trump,
                    declarer,
                    bid: self.highest_bid,
                    coinched: self.coinched,
                    recontra: self.recontra,
                },
                self.dealer,
                self.announcements,
            ));
            return;
        }
        if self.variant == Variant::Pilotta {
            let suit = trump.suit().expect("a Pilotta contract names a suit");
            self.completed_board = Some(GameBoard::from_pilotta(
                self.hands.clone(),
                PilottaContract {
                    trump: suit,
                    declarer,
                    bid: self.highest_bid,
                    doublings: self.doublings,
                },
                self.dealer,
                self.announcements,
            ));
            return;
        }
        if self.variant == Variant::Bulgarian {
            self.completed_board = Some(GameBoard::from_bulgarian(
                self.hands.clone(),
                trump,
                declarer,
                self.dealer,
                self.announcements,
            ));
            return;
        }
        self.completed_board = Some(GameBoard::from_contract(
            self.hands.clone(),
            trump,
            declarer,
            self.highest_bid,
            self.coinched,
            self.dealer,
            self.announcements,
        ));
    }

    fn require_contree(&self) -> Result<(), GameError> {
        if self.variant == Variant::Contree {
            Ok(())
        } else {
            Err(GameError::ContractOnlyInContree)
        }
    }

    fn require_active(&self, seat: Seat) -> Result<(), GameError> {
        if self.completed_board.is_some() {
            return Err(GameError::AuctionEnded);
        }
        if self.active != seat {
            return Err(GameError::NotYourTurn);
        }
        Ok(())
    }
}
