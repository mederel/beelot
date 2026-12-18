//! Card play of one round: turn order, legal cards, belote, announcements, tricks and scoring.

use serde::{Deserialize, Serialize};

use crate::announcements::{self, Declared};
use crate::bidding::SeatCall;
use crate::card::{
    Card, ClassicRules, Direction, KlaverjasRules, Rank, SchieberRules, Seat, Suit, Team, Trump,
    Variant,
};
use crate::coiffeur::CoiffeurChoice;
use crate::deck::{self, Deck};
use crate::differenzler::DifferenzlerRound;
use crate::error::GameError;
use crate::roem;
use crate::rules::{self, Trumping};
use crate::scoring::{self, Declaration, RoundResult, RoundSummary, Totals};

/// A card played from the given seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatCard {
    pub seat: Seat,
    pub card: Card,
}

/// A trick of a round, for its review (US-066): the cards in play order, the first being the lead,
/// and the seat that won it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedTrick {
    pub cards: Vec<SeatCard>,
    pub winner: Seat,
}

fn four() -> usize {
    4
}

fn is_four(players: &usize) -> bool {
    *players == 4
}

/// A seat's view of the card play, for bots: the hand in dealt order, its legal cards, the
/// contract and every card played so far.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayView {
    pub seat: Seat,
    pub hand: Vec<Card>,
    pub legal_cards: Vec<Card>,
    pub trump: Trump,
    pub variant: Variant,
    pub contract_value: i32,
    pub coinched: bool,
    pub declaring_seat: Seat,
    pub tricks: Vec<Vec<SeatCard>>,
    pub current_trick: Vec<SeatCard>,
    pub announcements: bool,
    pub revealed_announcements: Vec<Declaration>,
    /// How many seats play the round.
    #[serde(default = "four", skip_serializing_if = "is_four")]
    pub players: usize,
    /// Differenzler (US-222): each seat's prediction; empty in the team games.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub predictions: Vec<u16>,
    /// The direction the seats play in (US-225); clockwise in fixtures recorded before.
    #[serde(default)]
    pub direction: Direction,
    /// The calls of the auction that chose the contract, for the bots that read them (US-238);
    /// empty when the round was set up without an auction.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub auction: Vec<SeatCall>,
}

impl PlayView {
    /// Whether this seat is on the declaring team.
    pub fn declaring(&self) -> bool {
        self.seat % 2 == self.declaring_seat % 2
    }
}

/// A seat's King and Queen of a trump suit: a Belote, declared on the first card and scored on the
/// second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Belote {
    pub seat: Seat,
    pub suit: Suit,
}

/// The latest Belote card played: the first of a pair declares Belote, the second Rebelote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BeloteDeclaration {
    pub seat: Seat,
    pub rebelote: bool,
}

/// The contract a Bazar Blot bazar ended on (US-216).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BazarContract {
    pub trump: Trump,
    pub declarer: Seat,
    /// 8 to 24, or 25 for kaput.
    pub bid: i32,
    /// An opponent said contra.
    pub coinched: bool,
    /// The bidding team answered recontra.
    pub recontra: bool,
}

/// The contract a Pilotta auction ended on (US-217).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PilottaContract {
    pub trump: Suit,
    pub declarer: Seat,
    /// 8 to 25 tens of points.
    pub bid: i32,
    /// How far the double climbed: 0 none, 1 double, 2 redouble, 3 and 4 Vida's third and fourth.
    pub doublings: u8,
}

/// The contract of a Schieber deal (US-220): the mode chosen, by whom, and whether forehand pushed the choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchieberContract {
    pub trump: Trump,
    pub chooser: Seat,
    pub pushed: bool,
}

/// The contract of a Coiffeur deal (US-221): the cell and its play, who chose, and whether forehand pushed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoiffeurContract {
    pub choice: CoiffeurChoice,
    pub chooser: Seat,
    pub pushed: bool,
}

/// A Differenzler deal (US-222): the card that set the trump suit and each seat's prediction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DifferenzlerContract {
    pub trump_card: Card,
    /// By seat, one for each player.
    pub predictions: Vec<u16>,
}

#[derive(Debug, Clone)]
pub struct GameBoard {
    hands: [Vec<Card>; 4],
    trump: Trump,
    declarer: Seat,
    variant: Variant,
    /// How many seats play this round.
    seats: usize,
    contract_value: i32,
    coinched: bool,
    /// Bazar Blot: the contra was answered with a recontra (US-216).
    recontra: bool,
    /// Pilotta: how far the double climbed (US-217); 0 elsewhere.
    doublings: u8,
    /// Schieber: forehand pushed the choice of the trump (US-220).
    pushed: bool,
    schieber_rules: SchieberRules,
    /// Coiffeur: the cell and its play (US-221); `trump` follows the play's mode trick by trick.
    coiffeur: Option<CoiffeurChoice>,
    dealer: Seat,
    announcements: bool,
    current_trick: Vec<SeatCard>,
    completed_trick: Vec<SeatCard>,
    tricks: Vec<Vec<SeatCard>>,
    /// The seat that won each trick of `tricks`.
    trick_winners: Vec<Seat>,
    /// Differenzler (US-222): the contract; `None` in the team games.
    differenzler: Option<DifferenzlerContract>,
    /// Differenzler: each seat's card points, the last trick's included.
    seat_points: [u16; 4],
    /// Differenzler: each seat's tricks as a face-down pile, top card first.
    seat_piles: [Vec<Card>; 4],
    /// Each team's tricks as a face-down pile, top card first (US-085).
    north_south_pile: Vec<Card>,
    east_west_pile: Vec<Card>,
    active: Seat,
    completed_tricks: usize,
    next_leader: Seat,
    north_south_score: i32,
    east_west_score: i32,
    north_south_card_points: i32,
    east_west_card_points: i32,
    north_south_dix_de_der: i32,
    east_west_dix_de_der: i32,
    north_south_tricks: i32,
    reviewing: bool,
    /// One per trump suit in which a seat holds both the King and the Queen.
    belotes: Vec<Belote>,
    /// How many cards of each Belote have been played, in the order of `belotes`.
    belote_cards_played: Vec<u32>,
    belote_bonus_by_team: [i32; 2],
    /// The Belote bonus of the team that made the latest Rebelote.
    belote_bonus: i32,
    last_belote: Option<BeloteDeclaration>,
    round_result: Option<RoundResult>,
    declared: Vec<Declared>,
    revealed: Vec<Declaration>,
    auction: Vec<SeatCall>,
    north_south_announcements: i32,
    east_west_announcements: i32,
    /// Klaverjas: the roem of each trick of `tricks`, scored by its winner's team.
    trick_roem: Vec<i32>,
    /// How a player who cannot follow must trump: the Belote rule, or the Klaverjas rule set's.
    trumping: Trumping,
    /// The rule options of a Classic table (US-225): direction, capot, belote, forced jack.
    classic_rules: ClassicRules,
}

fn has_belote(hand: &[Card], suit: Suit) -> bool {
    hand.contains(&Card::new(Rank::King, suit)) && hand.contains(&Card::new(Rank::Queen, suit))
}

impl GameBoard {
    /// A classic Belote round; the seat after the dealer leads. With `announcements`, seats may
    /// declare them on their first card.
    pub fn from_bidding(
        hands: [Vec<Card>; 4],
        trump: Suit,
        declarer: Seat,
        dealer: Seat,
        announcements: bool,
    ) -> Self {
        assert!(
            hands.iter().all(|hand| hand.len() == 8),
            "Every player must have eight cards."
        );
        Self::new(
            hands,
            trump.into(),
            declarer,
            Variant::Classic,
            82,
            false,
            dealer,
            announcements,
        )
    }

    /// A Bela round (US-218): the Classic round with announcements ("zvanje") always on; the caller
    /// is the declaring seat.
    pub fn from_bela(hands: [Vec<Card>; 4], trump: Suit, caller: Seat, dealer: Seat) -> Self {
        assert!(
            hands.iter().all(|hand| hand.len() == 8),
            "Every player must have eight cards."
        );
        Self::new(
            hands,
            trump.into(),
            caller,
            Variant::Bela,
            82,
            false,
            dealer,
            true,
        )
    }

    /// A Bulgarian belot round (US-215): any game, no contract value; the declarer must beat the defence.
    pub fn from_bulgarian(
        hands: [Vec<Card>; 4],
        trump: Trump,
        declarer: Seat,
        dealer: Seat,
        announcements: bool,
    ) -> Self {
        assert!(
            hands.iter().all(|hand| hand.len() == 8),
            "Every player must have eight cards."
        );
        Self::new(
            hands,
            trump,
            declarer,
            Variant::Bulgarian,
            0,
            false,
            dealer,
            announcements,
        )
    }

    /// A Klaverjas round under the given rule set (US-213, US-214): the seat that named the trump
    /// suit plays for its team. There are no announcements from the hand and no Belote: roem is
    /// found in each trick.
    pub fn from_klaverjas(
        hands: [Vec<Card>; 4],
        trump: Suit,
        player: Seat,
        dealer: Seat,
        rules: KlaverjasRules,
    ) -> Self {
        assert!(
            hands.iter().all(|hand| hand.len() == 8),
            "Every player must have eight cards."
        );
        let mut board = Self::new(
            hands,
            trump.into(),
            player,
            Variant::Klaverjas,
            82,
            false,
            dealer,
            false,
        );
        board.trumping = match rules {
            KlaverjasRules::Amsterdams => Trumping::Amsterdams,
            KlaverjasRules::Rotterdams => Trumping::Rotterdams,
        };
        board
    }

    /// A Contrée round with a contract from 80 to 160 in steps of ten.
    pub fn from_contract(
        hands: [Vec<Card>; 4],
        trump: Trump,
        declarer: Seat,
        contract_value: i32,
        coinched: bool,
        dealer: Seat,
        announcements: bool,
    ) -> Self {
        assert!(
            (80..=160).contains(&contract_value) && contract_value % 10 == 0,
            "Invalid Contrée contract."
        );
        assert!(
            hands.iter().all(|hand| hand.len() == 8),
            "A Contrée table needs four hands of eight cards."
        );
        Self::new(
            hands,
            trump,
            declarer,
            Variant::Contree,
            contract_value,
            coinched,
            dealer,
            announcements,
        )
    }

    /// A Bazar Blot round (US-216): a bid of 8 to 24, or 25 for kaput, in a suit or no trumps, maybe under contra or
    /// recontra.
    pub fn from_bazar_blot(
        hands: [Vec<Card>; 4],
        contract: BazarContract,
        dealer: Seat,
        announcements: bool,
    ) -> Self {
        assert!(
            (8..=crate::scoring::KAPUT_BID).contains(&contract.bid),
            "Invalid Bazar Blot bid."
        );
        assert!(
            contract.trump.suit_contract() || contract.trump == Trump::NoTrumps,
            "A Bazar Blot contract is a suit or no trumps."
        );
        assert!(
            hands.iter().all(|hand| hand.len() == 8),
            "A Bazar Blot table needs four hands of eight cards."
        );
        let mut board = Self::new(
            hands,
            contract.trump,
            contract.declarer,
            Variant::BazarBlot,
            contract.bid,
            contract.coinched,
            dealer,
            announcements,
        );
        board.recontra = contract.recontra;
        board
    }

    /// A Pilotta round (US-217): a bid of 8 to 25 tens in a suit, maybe doubled; a player who cannot follow trumps,
    /// even over their partner.
    pub fn from_pilotta(
        hands: [Vec<Card>; 4],
        contract: PilottaContract,
        dealer: Seat,
        announcements: bool,
    ) -> Self {
        assert!(
            (8..=crate::scoring::PILOTTA_MAX_BID).contains(&contract.bid),
            "Invalid Pilotta bid."
        );
        assert!(
            contract.doublings <= 4,
            "The double climbs four steps at most."
        );
        assert!(
            hands.iter().all(|hand| hand.len() == 8),
            "A Pilotta table needs four hands of eight cards."
        );
        let mut board = Self::new(
            hands,
            contract.trump.into(),
            contract.declarer,
            Variant::Pilotta,
            contract.bid,
            contract.doublings > 0,
            dealer,
            announcements,
        );
        board.recontra = contract.doublings > 1;
        board.doublings = contract.doublings;
        board.trumping = Trumping::Pilotta;
        board
    }

    /// A Schieber round (US-220): four hands of nine cards, the mode chosen by forehand or, after a push, by their
    /// partner; forehand (the player after the dealer) leads.
    pub fn from_schieber(
        hands: [Vec<Card>; 4],
        contract: SchieberContract,
        dealer: Seat,
        announcements: bool,
        rules: SchieberRules,
    ) -> Self {
        assert!(
            hands.iter().all(|hand| hand.len() == 9),
            "A Schieber table needs four hands of nine cards."
        );
        assert!(
            contract.trump != Trump::AllTrumps,
            "Schieber has no all-trumps contract."
        );
        let mut board = Self::new(
            hands,
            contract.trump,
            contract.chooser,
            Variant::Schieber,
            0,
            false,
            dealer,
            announcements,
        );
        board.pushed = contract.pushed;
        board.schieber_rules = rules;
        board.trumping = Trumping::Jass;
        board
    }

    /// A Coiffeur round (US-221): as Schieber, with the cell's play deciding each trick's mode, no Weis and no Stöck;
    /// forehand (the player after the dealer) leads.
    pub fn from_coiffeur(hands: [Vec<Card>; 4], contract: CoiffeurContract, dealer: Seat) -> Self {
        assert!(
            hands.iter().all(|hand| hand.len() == 9),
            "A Coiffeur table needs four hands of nine cards."
        );
        assert!(contract.choice.fits(), "The play is the cell's contract.");
        let mut board = Self::new(
            hands,
            contract.choice.play.mode(0),
            contract.chooser,
            Variant::Coiffeur,
            0,
            false,
            dealer,
            false,
        );
        board.pushed = contract.pushed;
        board.coiffeur = Some(contract.choice);
        board.trumping = Trumping::Jass;
        board
    }

    /// Coiffeur: the cell and what is played in it (US-221).
    pub fn coiffeur(&self) -> Option<CoiffeurChoice> {
        self.coiffeur
    }

    /// A Klaberjass round (US-219): two seats with nine cards each; the non-dealer leads and nine
    /// tricks are played. Scored as Classic Belote, without announcements.
    pub fn from_klaberjass(
        hands: [Vec<Card>; 4],
        trump: Suit,
        declarer: Seat,
        dealer: Seat,
    ) -> Self {
        assert!(
            hands[..2].iter().all(|hand| hand.len() == 9) && hands[2..].iter().all(Vec::is_empty),
            "Klaberjass deals nine cards to each of two seats."
        );
        Self::new(
            hands,
            trump.into(),
            declarer,
            Variant::Klaberjass,
            82,
            false,
            dealer,
            false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn new(
        hands: [Vec<Card>; 4],
        trump: Trump,
        declarer: Seat,
        variant: Variant,
        contract_value: i32,
        coinched: bool,
        dealer: Seat,
        announcements: bool,
    ) -> Self {
        assert!(
            declarer < variant.seat_count() && dealer < variant.seat_count(),
            "A seat is numbered below the seat count."
        );
        let mut belotes = Vec::new();
        // Klaverjas's king and queen of trumps are roem of the trick they fall in, not a Belote.
        let belote_suits = Suit::ALL.into_iter().filter(|&suit| {
            // Coiffeur counts card points only: no Stöck (US-221).
            !matches!(
                variant,
                Variant::Klaverjas | Variant::Coiffeur | Variant::Differenzler
            ) && trump.is_trump(suit)
        });
        for suit in belote_suits {
            for (seat, hand) in hands.iter().enumerate() {
                if has_belote(hand, suit) {
                    belotes.push(Belote { seat, suit });
                }
            }
        }
        Self {
            hands,
            trump,
            declarer,
            variant,
            seats: variant.seat_count(),
            contract_value,
            coinched,
            recontra: false,
            doublings: 0,
            pushed: false,
            schieber_rules: SchieberRules::default(),
            coiffeur: None,
            dealer,
            announcements,
            current_trick: Vec::new(),
            completed_trick: Vec::new(),
            tricks: Vec::new(),
            trick_winners: Vec::new(),
            differenzler: None,
            seat_points: [0; 4],
            seat_piles: Default::default(),
            north_south_pile: Vec::new(),
            east_west_pile: Vec::new(),
            active: (dealer + 1) % variant.seat_count(),
            completed_tricks: 0,
            next_leader: 0,
            north_south_score: 0,
            east_west_score: 0,
            north_south_card_points: 0,
            east_west_card_points: 0,
            north_south_dix_de_der: 0,
            east_west_dix_de_der: 0,
            north_south_tricks: 0,
            reviewing: false,
            belote_cards_played: vec![0; belotes.len()],
            belotes,
            belote_bonus_by_team: [0; 2],
            belote_bonus: 0,
            last_belote: None,
            round_result: None,
            declared: Vec::new(),
            revealed: Vec::new(),
            auction: Vec::new(),
            north_south_announcements: 0,
            east_west_announcements: 0,
            trick_roem: Vec::new(),
            trumping: if variant == Variant::Klaverjas {
                Trumping::Amsterdams
            } else {
                Trumping::Belote
            },
            classic_rules: ClassicRules::default(),
        }
    }

    /// The rule options this round is played by (US-225); the default (classic) rules unless set.
    /// When no card has been played yet, the first leader follows the new direction.
    pub fn with_classic_rules(mut self, rules: ClassicRules) -> Self {
        self.classic_rules = rules;
        if self.completed_tricks == 0 && self.current_trick.is_empty() {
            self.active = self.direction().next(self.dealer, self.seats());
        }
        self
    }

    pub fn classic_rules(&self) -> ClassicRules {
        self.classic_rules
    }

    /// The direction the seats are played in: the Classic table's (US-225), clockwise elsewhere.
    pub fn direction(&self) -> Direction {
        if self.variant == Variant::Classic {
            self.classic_rules.direction
        } else {
            Direction::Clockwise
        }
    }

    /// A Differenzler round (US-222): as many seats as predictions, trumps the suit of the contract's card; the
    /// player after the dealer leads.
    pub fn from_differenzler(
        hands: [Vec<Card>; 4],
        contract: DifferenzlerContract,
        dealer: Seat,
    ) -> Self {
        let seats = contract.predictions.len();
        assert!(
            (3..=4).contains(&seats) && dealer < seats,
            "Differenzler seats three or four players."
        );
        assert!(
            hands
                .iter()
                .enumerate()
                .all(|(seat, hand)| { hand.len() == if seat < seats { 36 / seats } else { 0 } }),
            "The whole deck is dealt."
        );
        let mut board = Self::new(
            hands,
            contract.trump_card.suit.into(),
            (dealer + 1) % seats,
            Variant::Differenzler,
            0,
            false,
            dealer,
            false,
        );
        board.seats = seats;
        board.active = (dealer + 1) % seats;
        board.trumping = Trumping::Differenzler;
        board.differenzler = Some(contract);
        board
    }

    /// Differenzler: each seat's prediction; empty in the team games.
    pub fn predictions(&self) -> &[u16] {
        self.differenzler
            .as_ref()
            .map_or(&[], |contract| &contract.predictions)
    }

    /// Differenzler: the card points the seat has taken so far.
    pub fn seat_points(&self, seat: Seat) -> u16 {
        self.seat_points[seat]
    }

    /// Differenzler: the card that set the trump suit, shown until the first card is led.
    pub fn trump_card(&self) -> Option<Card> {
        let untouched = self.current_trick.is_empty() && self.completed_tricks == 0;
        self.differenzler
            .as_ref()
            .filter(|_| untouched)
            .map(|contract| contract.trump_card)
    }

    /// How a player who cannot follow must trump in this round.
    pub fn trumping(&self) -> Trumping {
        self.trumping
    }

    /// Klaverjas: the roem of the trick being reviewed, scored by the team that won it; 0 otherwise.
    pub fn reviewed_trick_roem(&self) -> i32 {
        if self.reviewing {
            self.trick_roem.last().copied().unwrap_or(0)
        } else {
            0
        }
    }

    /// Plays the card. With `declare` on the seat's first card, and announcements on, the
    /// announcements of the hand are declared before the card leaves it; otherwise `declare` is
    /// ignored.
    pub fn play(&mut self, seat: Seat, card: Card, declare: bool) -> Result<(), GameError> {
        if seat != self.active {
            return Err(GameError::NotYourTurn);
        }
        if !self.legal_cards(seat).contains(&card) {
            return Err(GameError::IllegalCard);
        }
        self.register_belote(seat, card);
        if self.announcements && declare && self.hands[seat].len() == self.tricks_per_round() {
            let found = announcements::find_for(self.variant, &self.hands[seat], self.trump);
            if !found.is_empty() {
                self.declared.push(Declared {
                    seat,
                    announcements: found,
                });
            }
        }
        let position = self.hands[seat]
            .iter()
            .position(|held| *held == card)
            .expect("a legal card is in the hand");
        self.hands[seat].remove(position);
        self.current_trick.push(SeatCard { seat, card });
        self.active = self.direction().next(self.active, self.seats());
        if self.current_trick.len() == self.seats() {
            self.resolve_trick();
        }
        Ok(())
    }

    /// Moves on from a reviewed trick. Once each seat holds a single card, the last trick is
    /// played for them, starting with its leader.
    pub fn continue_after_trick(&mut self) -> Result<(), GameError> {
        if self.round_result.is_some() {
            return Err(GameError::RoundEnded);
        }
        if !self.reviewing {
            return Err(GameError::NoCompletedTrick);
        }
        self.current_trick.clear();
        self.reviewing = false;
        self.active = self.next_leader;
        if self.completed_tricks + 1 == self.tricks_per_round() {
            while !self.reviewing {
                let seat = self.active;
                let card = self.hands[seat][0];
                self.play(seat, card, false)?;
            }
        }
        Ok(())
    }

    pub fn legal_cards(&self, seat: Seat) -> Vec<Card> {
        if self.reviewing || seat != self.active {
            return Vec::new();
        }
        let trick: Vec<Card> = self
            .current_trick
            .iter()
            .map(|played| played.card)
            .collect();
        rules::legal_cards_in(
            self.variant.ranking(),
            &self.hands[seat],
            &trick,
            self.trump,
            self.trumping(),
        )
    }

    /// The seat's cards that may not be played now, with why, in hand order. Empty, like
    /// `legal_cards`, while a trick is reviewed or when it is not the seat's turn.
    pub fn illegal_cards(&self, seat: Seat) -> Vec<(Card, rules::IllegalReason)> {
        if self.reviewing || seat != self.active {
            return Vec::new();
        }
        let trick: Vec<Card> = self
            .current_trick
            .iter()
            .map(|played| played.card)
            .collect();
        self.hands[seat]
            .iter()
            .filter_map(|&card| {
                let hand = &self.hands[seat];
                rules::illegal_reason_in(
                    self.variant.ranking(),
                    hand,
                    &trick,
                    self.trump,
                    self.trumping(),
                    card,
                )
                .map(|reason| (card, reason))
            })
            .collect()
    }

    /// What the seat can see when choosing a card: its own hand in dealt order, its legal cards,
    /// the contract and every card played so far with the seat that played it.
    /// Whether the round is played with announcements.
    pub fn announcements(&self) -> bool {
        self.announcements
    }

    pub fn play_view(&self, seat: Seat) -> PlayView {
        assert!(
            seat < self.seats(),
            "A seat is numbered below the seat count."
        );
        PlayView {
            seat,
            hand: self.hands[seat].clone(),
            legal_cards: self.legal_cards(seat),
            trump: self.trump,
            variant: self.variant,
            contract_value: self.contract_value,
            coinched: self.coinched,
            declaring_seat: self.declarer,
            tricks: self.tricks.clone(),
            current_trick: if self.reviewing {
                Vec::new()
            } else {
                self.current_trick.clone()
            },
            announcements: self.announcements,
            revealed_announcements: self.revealed.clone(),
            players: self.seats(),
            predictions: self.predictions().to_vec(),
            direction: self.direction(),
            auction: self.auction.clone(),
        }
    }

    /// Records the calls of the auction that led to this round (US-238).
    pub fn with_auction(mut self, auction: Vec<SeatCall>) -> Self {
        self.auction = auction;
        self
    }

    /// The tricks played so far, in order, each with its winner.
    pub fn review(&self) -> Vec<ReviewedTrick> {
        self.tricks
            .iter()
            .zip(&self.trick_winners)
            .map(|(cards, &winner)| ReviewedTrick {
                cards: cards.clone(),
                winner,
            })
            .collect()
    }

    /// The finished round's contract and result, or `None` while the round is being played.
    pub fn round_summary(&self) -> Option<RoundSummary> {
        self.round_result.as_ref().map(|result| RoundSummary {
            declaring_team: Team::of(self.declarer),
            trump: self
                .coiffeur
                .map_or(self.trump, |choice| choice.play.mode(0)),
            contract_value: matches!(
                self.variant,
                Variant::Contree | Variant::BazarBlot | Variant::Pilotta
            )
            .then_some(self.contract_value),
            coinched: self.coinched,
            recontra: self.recontra,
            doublings: self.doublings,
            // Pilotta (US-217): a defence taking every trick wins the match.
            ends_match: self.variant == Variant::Pilotta
                && result.capot_team == Some(Team::of(self.declarer).other()),
            multiplier: match self.coiffeur {
                Some(choice) => Some(choice.cell.multiplier()),
                None => (self.variant == Variant::Schieber)
                    .then(|| scoring::schieber_multiplier(self.trump, self.schieber_rules)),
            },
            pushed: self.pushed,
            coiffeur: self.coiffeur,
            differenzler: self
                .differenzler
                .as_ref()
                .map(|contract| DifferenzlerRound {
                    dealer: self.dealer,
                    predictions: contract.predictions.clone(),
                    points: self.seat_points[..self.seats].to_vec(),
                }),
            result: result.clone(),
        })
    }

    /// How many seats play this round.
    pub fn seats(&self) -> usize {
        self.seats
    }

    /// How many tricks the round has: eight, nine in Klaberjass and the Jass games, twelve for three Differenzler
    /// players.
    pub fn tricks_per_round(&self) -> usize {
        if self.differenzler.is_some() {
            return 36 / self.seats;
        }
        self.variant.tricks_per_round()
    }

    pub fn active_seat(&self) -> Seat {
        self.active
    }

    pub fn reviewing_completed_trick(&self) -> bool {
        self.reviewing
    }

    /// The tricks a team has won, as a face-down pile listed from its top card: each trick goes on
    /// top of the earlier ones, its first card on top (US-085).
    pub fn trick_pile(&self, north_south: bool) -> &[Card] {
        if north_south {
            &self.north_south_pile
        } else {
            &self.east_west_pile
        }
    }

    /// The cards of the finished deal, gathered for the next one without a shuffle: each team
    /// counts its pile, then the next dealer's team puts its counted pile on top of the other.
    /// `None` until the round is played.
    pub fn gathered_deck(&self, next_dealer: Seat) -> Option<Deck> {
        self.round_result.as_ref()?;
        if self.differenzler.is_some() {
            return Some(Deck::gathered_seat_piles(&self.seat_piles[..self.seats]));
        }
        if self.variant == Variant::Klaberjass {
            // The talon's cards were never played: the piles are not the whole deck.
            return None;
        }
        Some(Deck::gathered_piles(
            &self.north_south_pile,
            &self.east_west_pile,
            next_dealer.is_multiple_of(2),
        ))
    }

    pub fn round_result(&self) -> Option<&RoundResult> {
        self.round_result.as_ref()
    }

    pub fn trump(&self) -> Trump {
        self.trump
    }

    pub fn variant(&self) -> Variant {
        self.variant
    }

    pub fn contract_value(&self) -> i32 {
        self.contract_value
    }

    pub fn coinched(&self) -> bool {
        self.coinched
    }

    /// Pilotta: how far the double climbed (US-217).
    pub fn doublings(&self) -> u8 {
        self.doublings
    }

    /// Bazar Blot: whether the contra was answered with a recontra.
    pub fn recontra(&self) -> bool {
        self.recontra
    }

    pub fn declarer(&self) -> Seat {
        self.declarer
    }

    pub fn dealer(&self) -> Seat {
        self.dealer
    }

    pub fn hand(&self, seat: Seat) -> &[Card] {
        &self.hands[seat]
    }

    /// The completed trick while it is being reviewed, otherwise the trick in progress.
    pub fn visible_trick(&self) -> &[SeatCard] {
        if self.reviewing {
            &self.completed_trick
        } else {
            &self.current_trick
        }
    }

    pub fn completed_tricks(&self) -> usize {
        self.completed_tricks
    }

    /// The cards that `continue_after_trick` plays for the seats, in the order it plays them, once the trick before
    /// the last one is collected. Empty otherwise.
    pub fn last_trick_plays(&self) -> Vec<(Seat, Card)> {
        if !self.reviewing
            || self.round_result.is_some()
            || self.completed_tricks + 1 != self.tricks_per_round()
        {
            return Vec::new();
        }
        let mut seat = self.next_leader;
        (0..self.seats())
            .map(|_| {
                let play = (seat, self.hands[seat][0]);
                seat = self.direction().next(seat, self.seats());
                play
            })
            .collect()
    }

    pub fn next_leader(&self) -> Seat {
        self.next_leader
    }

    /// The live scores of North-South and East-West.
    pub fn scores(&self) -> (i32, i32) {
        (self.north_south_score, self.east_west_score)
    }

    /// The round's Belotes: at most one in a suit contract, up to four under all trumps, none under
    /// no trumps.
    pub fn belotes(&self) -> &[Belote] {
        &self.belotes
    }

    pub fn last_belote(&self) -> Option<BeloteDeclaration> {
        self.last_belote
    }

    /// The Belote bonus scored so far by the team of the latest Rebelote.
    pub fn belote_bonus(&self) -> i32 {
        self.belote_bonus
    }

    /// The announcements declared on the first trick, in declaration order.
    pub fn declared(&self) -> &[Declared] {
        &self.declared
    }

    /// Every declaration, once the first trick is over; empty until then.
    pub fn revealed(&self) -> &[Declaration] {
        &self.revealed
    }

    /// The last trick's bonus: 10, and 5 in the Jass games (US-220).
    fn last_trick_bonus(&self) -> i32 {
        if self.variant.ranking() == rules::Ranking::Jass {
            5
        } else {
            10
        }
    }

    /// Schieber: whether forehand pushed the choice of the trump (US-220).
    pub fn pushed(&self) -> bool {
        self.pushed
    }

    /// Schieber: the rule set the round is scored by (US-220).
    pub fn schieber_rules(&self) -> SchieberRules {
        self.schieber_rules
    }

    fn trick_points(&self, trick: &[SeatCard]) -> i32 {
        trick
            .iter()
            .map(|played| rules::points_in(self.variant.ranking(), played.card, self.trump))
            .sum()
    }

    fn resolve_trick(&mut self) {
        let cards: Vec<Card> = self
            .current_trick
            .iter()
            .map(|played| played.card)
            .collect();
        let winner =
            self.current_trick[rules::winning_index_in(self.variant.ranking(), &cards, self.trump)];
        let mut points = self.trick_points(&self.current_trick);
        let last_trick = self.completed_tricks + 1 == self.tricks_per_round();
        let last_trick_bonus = self.last_trick_bonus();
        if last_trick {
            points += last_trick_bonus;
        }
        let card_points = points - if last_trick { last_trick_bonus } else { 0 };
        if self.variant == Variant::Klaverjas {
            let roem = roem::points(&cards, self.trump);
            self.trick_roem.push(roem);
            points += roem;
            if winner.seat.is_multiple_of(2) {
                self.north_south_announcements += roem;
            } else {
                self.east_west_announcements += roem;
            }
        }
        self.next_leader = winner.seat;
        if self.differenzler.is_some() {
            self.seat_points[winner.seat] +=
                u16::try_from(points).expect("a trick's points are positive");
            self.seat_piles[winner.seat] = deck::pile_trick(&self.seat_piles[winner.seat], &cards);
            self.finish_trick(winner.seat);
            return;
        }
        let pile = if self.next_leader.is_multiple_of(2) {
            &mut self.north_south_pile
        } else {
            &mut self.east_west_pile
        };
        *pile = deck::pile_trick(pile, &cards);
        if self.next_leader.is_multiple_of(2) {
            self.north_south_tricks += 1;
            self.north_south_score += points;
            self.north_south_card_points += card_points;
            if last_trick {
                self.north_south_dix_de_der = last_trick_bonus;
            }
        } else {
            self.east_west_score += points;
            self.east_west_card_points += card_points;
            if last_trick {
                self.east_west_dix_de_der = last_trick_bonus;
            }
        }
        self.finish_trick(winner.seat);
    }

    /// Puts the trick won by `winner` up for review, and scores the round after the last one.
    fn finish_trick(&mut self, winner: Seat) {
        self.completed_trick = self.current_trick.clone();
        self.tricks.push(self.completed_trick.clone());
        self.trick_winners.push(winner);
        self.completed_tricks += 1;
        self.reviewing = true;
        if let Some(choice) = self.coiffeur
            && self.completed_tricks < self.tricks_per_round()
        {
            // Slalom and Gustav change the order from trick to trick (US-221).
            self.trump = choice.play.mode(self.completed_tricks);
        }
        if self.completed_tricks == 1 {
            self.reveal_announcements();
        }
        if self.completed_tricks == self.tricks_per_round() {
            self.calculate_round_result();
        }
    }

    fn calculate_round_result(&mut self) {
        let [north_south_belote, east_west_belote] = self.belote_bonus_by_team;
        let totals = Totals {
            variant: self.variant,
            north_south_declares: self.declarer.is_multiple_of(2),
            contract_value: self.contract_value,
            coinched: self.coinched,
            recontra: self.recontra,
            no_trumps: self.trump == Trump::NoTrumps,
            doublings: self.doublings,
            north_south_jack_of_trumps: self.north_south_won_jack_of_trumps(),
            north_south_card_points: self.north_south_card_points,
            east_west_card_points: self.east_west_card_points,
            north_south_dix_de_der: self.north_south_dix_de_der,
            east_west_dix_de_der: self.east_west_dix_de_der,
            north_south_belote,
            east_west_belote,
            north_south_tricks: self.north_south_tricks,
            north_south_announcements: self.north_south_announcements,
            east_west_announcements: self.east_west_announcements,
            capot_points: self.classic_rules.capot_points,
        };
        self.round_result = Some(if self.differenzler.is_some() {
            scoring::score_individual()
        } else if let Some(choice) = self.coiffeur {
            scoring::score_coiffeur(&totals, choice.cell.multiplier())
        } else if self.variant == Variant::Schieber {
            let multiplier = scoring::schieber_multiplier(self.trump, self.schieber_rules);
            scoring::score_schieber(&totals, &self.revealed, multiplier)
        } else {
            scoring::score(&totals, &self.revealed)
        });
    }

    /// Whether North–South won the Jack of trumps in their tricks: Pilotta's rounding favours its team (US-217).
    fn north_south_won_jack_of_trumps(&self) -> bool {
        self.tricks
            .iter()
            .zip(&self.trick_winners)
            .any(|(trick, &winner)| {
                winner.is_multiple_of(2)
                    && trick.iter().any(|played| {
                        played.card.rank == Rank::Jack && self.trump.is_trump(played.card.suit)
                    })
            })
    }

    /// Only the team with the best announcement scores, all of its own; its points join the live
    /// score at once. In Pilotta, a tie no trump breaks scores nothing, and every declaration is shown (US-217).
    fn reveal_announcements(&mut self) {
        let best = announcements::best_seat_for(self.variant, &self.declared, self.trump);
        if best.is_none() && (self.variant != Variant::Pilotta || self.declared.is_empty()) {
            return;
        }
        let scoring_parity = best.map(|seat| seat % 2);
        let mut declarations = Vec::new();
        for entry in &self.declared {
            let scored = Some(entry.seat % 2) == scoring_parity;
            declarations.push(Declaration {
                seat: entry.seat,
                announcements: entry.announcements.clone(),
                scored,
            });
            if !scored {
                continue;
            }
            let points: i32 = entry.announcements.iter().map(|a| a.value).sum();
            if scoring_parity == Some(0) {
                self.north_south_announcements =
                    self.north_south_announcements.wrapping_add(points);
            } else {
                self.east_west_announcements = self.east_west_announcements.wrapping_add(points);
            }
        }
        self.north_south_score = self
            .north_south_score
            .wrapping_add(self.north_south_announcements);
        self.east_west_score = self
            .east_west_score
            .wrapping_add(self.east_west_announcements);
        self.revealed = declarations;
    }

    fn register_belote(&mut self, seat: Seat, card: Card) {
        if !matches!(card.rank, Rank::King | Rank::Queen) {
            return;
        }
        let Some(index) = self
            .belotes
            .iter()
            .position(|belote| belote.seat == seat && belote.suit == card.suit)
        else {
            return;
        };
        self.belote_cards_played[index] += 1;
        let rebelote = self.belote_cards_played[index] == 2;
        self.last_belote = Some(BeloteDeclaration { seat, rebelote });
        if !rebelote {
            return;
        }
        let bonus = self.classic_rules.belote_points;
        if seat.is_multiple_of(2) {
            self.north_south_score += bonus;
        } else {
            self.east_west_score += bonus;
        }
        self.belote_bonus_by_team[seat % 2] += bonus;
        self.belote_bonus = self.belote_bonus_by_team[seat % 2];
    }
}
