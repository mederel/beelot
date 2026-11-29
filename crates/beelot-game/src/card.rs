use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A seat at the table, 0 to 3, clockwise.
pub type Seat = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];

    pub fn ordinal(self) -> usize {
        self as usize
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Suit::Clubs => "Clubs",
            Suit::Diamonds => "Diamonds",
            Suit::Hearts => "Hearts",
            Suit::Spades => "Spades",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Suit::Clubs => "♣",
            Suit::Diamonds => "♦",
            Suit::Hearts => "♥",
            Suit::Spades => "♠",
        }
    }

    fn initial(self) -> char {
        match self {
            Suit::Clubs => 'C',
            Suit::Diamonds => 'D',
            Suit::Hearts => 'H',
            Suit::Spades => 'S',
        }
    }
}

/// What a round is played in: one of the four suits as trump, or, in Contrée, all trumps or no
/// trumps (US-063).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Trump {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
    AllTrumps,
    /// No trumps; in the Jass games, Obenabe: Ace high.
    NoTrumps,
    /// The Jass games' Undenufe (US-220): no trumps, Six high. Not in [`Trump::ALL`], which lists the Belote modes.
    BottomUp,
}

impl From<Suit> for Trump {
    fn from(suit: Suit) -> Self {
        match suit {
            Suit::Clubs => Trump::Clubs,
            Suit::Diamonds => Trump::Diamonds,
            Suit::Hearts => Trump::Hearts,
            Suit::Spades => Trump::Spades,
        }
    }
}

impl Trump {
    pub const ALL: [Trump; 6] = [
        Trump::Clubs,
        Trump::Diamonds,
        Trump::Hearts,
        Trump::Spades,
        Trump::AllTrumps,
        Trump::NoTrumps,
    ];

    /// The trump suit, or none under all trumps and no trumps.
    pub fn suit(self) -> Option<Suit> {
        match self {
            Trump::Clubs => Some(Suit::Clubs),
            Trump::Diamonds => Some(Suit::Diamonds),
            Trump::Hearts => Some(Suit::Hearts),
            Trump::Spades => Some(Suit::Spades),
            Trump::AllTrumps | Trump::NoTrumps | Trump::BottomUp => None,
        }
    }

    /// Whether cards of the given suit are trumps.
    pub fn is_trump(self, suit: Suit) -> bool {
        self == Trump::AllTrumps || self.suit() == Some(suit)
    }

    /// Whether one suit is trump, as in classic Belote.
    pub fn suit_contract(self) -> bool {
        self.suit().is_some()
    }

    pub fn ordinal(self) -> usize {
        self as usize
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Trump::AllTrumps => "All trumps",
            Trump::NoTrumps => "No trumps",
            Trump::BottomUp => "Bottom up",
            suit => suit.suit().expect("a suit contract").display_name(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Rank {
    /// Only in the 36-card Jass deck (US-220).
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

impl Rank {
    /// The eight ranks of the 32-card Belote deck, from 7 to ace.
    pub const ALL: [Rank; 8] = [
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
        Rank::Ace,
    ];

    /// The nine ranks of the 36-card Jass deck, from 6 to ace (US-220).
    pub const JASS: [Rank; 9] = [
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
        Rank::Ace,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "10",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        }
    }

    /// The label's polynomial hash (31 × the hash so far + each character), precomputed. The sampling bot
    /// mixes it into its seeds, so the values must not change.
    pub fn label_hash(self) -> i32 {
        match self {
            Rank::Six => 54,
            Rank::Seven => 55,
            Rank::Eight => 56,
            Rank::Nine => 57,
            Rank::Ten => 1567,
            Rank::Jack => 74,
            Rank::Queen => 81,
            Rank::King => 75,
            Rank::Ace => 65,
        }
    }

    fn from_label(label: &str) -> Option<Rank> {
        Rank::JASS.into_iter().find(|rank| rank.label() == label)
    }

    /// Position in the hand display order, trump suit or not.
    fn display_position(self, trump_suit: bool) -> usize {
        let order: [Rank; 9] = if trump_suit {
            [
                Rank::Six,
                Rank::Seven,
                Rank::Eight,
                Rank::Queen,
                Rank::King,
                Rank::Ten,
                Rank::Ace,
                Rank::Nine,
                Rank::Jack,
            ]
        } else {
            [
                Rank::Six,
                Rank::Seven,
                Rank::Eight,
                Rank::Nine,
                Rank::Jack,
                Rank::Queen,
                Rank::King,
                Rank::Ten,
                Rank::Ace,
            ]
        };
        order
            .iter()
            .position(|&rank| rank == self)
            .unwrap_or(usize::MAX)
    }
}

/// The deck a variant is dealt from (US-220).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeckKind {
    /// The 32 cards from 7 to ace of the Belote games.
    Piquet32,
    /// The 36 cards from 6 to ace of the Jass games.
    Jass36,
}

impl DeckKind {
    /// The ranks of each suit.
    pub fn ranks(self) -> &'static [Rank] {
        match self {
            DeckKind::Piquet32 => &Rank::ALL,
            DeckKind::Jass36 => &Rank::JASS,
        }
    }

    pub fn size(self) -> usize {
        4 * self.ranks().len()
    }

    /// Every card once: suits in order, then ranks from the lowest.
    pub fn cards(self) -> Vec<Card> {
        match self {
            DeckKind::Piquet32 => Card::deck(),
            DeckKind::Jass36 => Card::jass_deck(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

impl Card {
    pub fn new(rank: Rank, suit: Suit) -> Self {
        Self { rank, suit }
    }

    /// The 32 cards: suits in order, then ranks from 7 to ace.
    pub fn deck() -> Vec<Card> {
        Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.into_iter().map(move |rank| Card::new(rank, suit)))
            .collect()
    }

    /// The 36 cards of the Jass deck: suits in order, then ranks from 6 to ace (US-220).
    pub fn jass_deck() -> Vec<Card> {
        Suit::ALL
            .into_iter()
            .flat_map(|suit| {
                Rank::JASS
                    .into_iter()
                    .map(move |rank| Card::new(rank, suit))
            })
            .collect()
    }

    /// Sort key of `GameCard.displayOrder(trump)`: the trump suit first when there is one, then
    /// the other suits in order, each in its display order. No trump is the auction's natural
    /// order.
    pub fn display_key(self, trump: Option<Trump>) -> (usize, usize) {
        let suit_order = match trump.and_then(Trump::suit) {
            None => self.suit.ordinal(),
            Some(suit) if suit == self.suit => 0,
            Some(suit) => self.suit.ordinal() + usize::from(self.suit.ordinal() < suit.ordinal()),
        };
        let trump_card = trump.is_some_and(|trump| trump.is_trump(self.suit));
        (suit_order, self.rank.display_position(trump_card))
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.rank.label(), self.suit.initial())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseCardError(pub String);

impl fmt::Display for ParseCardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid card: {:?}", self.0)
    }
}

impl std::error::Error for ParseCardError {}

impl FromStr for Card {
    type Err = ParseCardError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || ParseCardError(s.to_string());
        let initial = s.chars().next_back().ok_or_else(err)?;
        let label = &s[..s.len() - initial.len_utf8()];
        let suit = Suit::ALL
            .into_iter()
            .find(|suit| suit.initial() == initial)
            .ok_or_else(err)?;
        let rank = Rank::from_label(label).ok_or_else(err)?;
        Ok(Card::new(rank, suit))
    }
}

impl Serialize for Card {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Card {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Variant {
    Classic,
    Contree,
    /// Bela, as played in Croatia, Bosnia and Serbia (US-218).
    Bela,
    /// Bulgarian belot (bridge-belote, US-215): ranked games, no contract value.
    Bulgarian,
    /// The two-player game of the family (US-219): seats 0 and 1.
    Klaberjass,
    /// Klaverjas with the Amsterdam rules, as played in the Netherlands (US-213).
    Klaverjas,
    /// Bazar Blot, the Belote of Armenia (US-216): bids of tens of points, contra, recontra and kaput, scored in tens.
    BazarBlot,
    /// Pilotta, the Belote of Cyprus, and Vida, its Greek cousin (US-217): bids of tens of points, a double that closes
    /// the auction, scored in tens.
    Pilotta,
    /// Schieber, the Jass of Switzerland (US-220): 36 cards, the trump chosen or pushed to the partner, Obenabe and
    /// Undenufe, Weis and Stöck, scores multiplied by the contract.
    Schieber,
    /// Coiffeur, the Jass of the slate (US-221): each team plays ten contracts once, multiplied ×1 to ×10, choosing or
    /// pushing as in Schieber; no Weis, no Stöck, twenty deals.
    Coiffeur,
    /// Differenzler, the individual Jass (US-222): three or four players predict their card points and pay the
    /// difference; no teams, no Weis, twelve deals.
    Differenzler,
}

impl Variant {
    /// The Swiss Jass games, played with the 36 cards: Schieber, Coiffeur and Differenzler.
    pub fn is_jass(self) -> bool {
        self.chooses_by_push() || self == Variant::Differenzler
    }

    /// The Jass games with a choice of the trump and a push to the partner: Schieber and Coiffeur.
    pub fn chooses_by_push(self) -> bool {
        matches!(self, Variant::Schieber | Variant::Coiffeur)
    }

    /// Whether the hints and the analysis of a round, whose search plays four hands under the Belote rules and counts
    /// no roem, are offered: not in Klaberjass (US-219), Klaverjas (US-213), Bazar Blot (US-216) nor Pilotta (US-217),
    /// scored in tens.
    pub fn has_hints(self) -> bool {
        !matches!(
            self,
            Variant::Klaberjass
                | Variant::Klaverjas
                | Variant::BazarBlot
                | Variant::Pilotta
                | Variant::Schieber
                | Variant::Coiffeur
                | Variant::Differenzler
        )
    }

    /// The card order and points the variant plays with.
    pub fn ranking(self) -> crate::rules::Ranking {
        if self.deck_kind() == DeckKind::Jass36 {
            crate::rules::Ranking::Jass
        } else {
            crate::rules::Ranking::Belote
        }
    }

    /// How many seats play the variant: four, and two for Klaberjass. A Differenzler table may seat three instead
    /// (US-222): its deal and board carry their own count.
    pub fn seat_count(self) -> usize {
        match self {
            Variant::Classic
            | Variant::Contree
            | Variant::Bela
            | Variant::Bulgarian
            | Variant::Klaverjas
            | Variant::BazarBlot
            | Variant::Pilotta
            | Variant::Schieber
            | Variant::Coiffeur
            | Variant::Differenzler => 4,
            Variant::Klaberjass => 2,
        }
    }

    /// The deck the variant is dealt from: 32 cards, and 36 in the Jass games (US-220).
    pub fn deck_kind(self) -> DeckKind {
        if self.is_jass() {
            DeckKind::Jass36
        } else {
            DeckKind::Piquet32
        }
    }

    /// How many tricks a round has: eight, and nine in Klaberjass and the Jass games (twelve at a three-player
    /// Differenzler table, which its board knows).
    pub fn tricks_per_round(self) -> usize {
        if matches!(
            self,
            Variant::Klaberjass | Variant::Schieber | Variant::Coiffeur | Variant::Differenzler
        ) {
            9
        } else {
            8
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Variant::Classic => "Classic Belote",
            Variant::Contree => "Contrée",
            Variant::Bela => "Bela",
            Variant::Bulgarian => "Bulgarian Belot",
            Variant::Klaberjass => "Klaberjass",
            Variant::Klaverjas => "Klaverjas",
            Variant::BazarBlot => "Bazar Blot",
            Variant::Pilotta => "Pilotta",
            Variant::Schieber => "Schieber",
            Variant::Coiffeur => "Coiffeur",
            Variant::Differenzler => "Differenzler",
        }
    }
}

/// The regional rule set of a Klaverjas table: how a player who cannot follow must trump (US-214).
/// Everything else (deal, trump choice, roem, scoring) is the same in both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum KlaverjasRules {
    /// Amsterdam (US-213): no need to trump while the partner is winning the trick.
    #[default]
    Amsterdams,
    /// Rotterdam and the south (US-214): trump, and overtrump, even over a winning partner.
    Rotterdams,
}

/// The rule set of a Schieber table (US-220): whether the contracts multiply the scores (♠ and ♣ ×1, ♥ and ♦ ×2,
/// Obenabe ×3, Undenufe ×4), which also sets the targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchieberRules {
    pub multipliers: bool,
}

impl Default for SchieberRules {
    fn default() -> Self {
        SchieberRules { multipliers: true }
    }
}

/// The rule set of a Pilotta table (US-217): how far the double may climb. Everything else is the same in both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PilottaRules {
    /// Cyprus: double ("Κλειστό") and redouble ("Ανοιχτό").
    #[default]
    Pilotta,
    /// Greece: the ladder of βίδα, κόντρα βίδα, τρίτη and τέταρτη βίδα.
    Vida,
}

impl PilottaRules {
    /// How many steps the double may climb: 2 in Pilotta, 4 in Vida.
    pub fn max_doublings(self) -> u8 {
        match self {
            PilottaRules::Pilotta => 2,
            PilottaRules::Vida => 4,
        }
    }
}

/// The direction the seats are played in around the table (US-225): seats 0..3 are numbered clockwise, so
/// clockwise play runs seat+1 and counter-clockwise play (Moroccan Belote) runs seat-1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Direction {
    /// Clockwise, the default of every variant but Moroccan Belote.
    #[default]
    Clockwise,
    /// Moroccan Belote (US-225): play runs counter-clockwise; forehand is the dealer's right.
    CounterClockwise,
}

impl Direction {
    /// The seat that plays after `seat` among `seats` seats.
    pub fn next(self, seat: Seat, seats: usize) -> Seat {
        match self {
            Direction::Clockwise => (seat + 1) % seats,
            Direction::CounterClockwise => (seat + seats - 1) % seats,
        }
    }

    /// The seat that plays before `seat`: the cutter, and the previous dealer.
    pub fn prev(self, seat: Seat, seats: usize) -> Seat {
        match self {
            Direction::Clockwise => (seat + seats - 1) % seats,
            Direction::CounterClockwise => (seat + 1) % seats,
        }
    }
}

/// The rule options of a Classic Belote table (US-225). Moroccan Belote (rasderb.com, read in full
/// 2026-11-29) is the counter-clockwise direction, the 252 capot and the forced take on an upturned
/// jack; everything else (deal, two bidding rounds, trump jack 20 and nine 14, 162 per deal, the
/// failed contract giving the opponents 162, the belote's 20, the announcements table, the target
/// 1000) is Classic's and stays the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClassicRules {
    pub direction: Direction,
    /// What taking every trick scores instead of the deal's 162: 250 in classic Belote, 252 in Morocco.
    pub capot_points: i32,
    /// The belote-rebelote bonus: 20, always counted, even on a failed contract.
    pub belote_points: i32,
    /// "الفورص": when the upturned card is a jack, the first player must take it.
    pub forced_jack: bool,
}

impl Default for ClassicRules {
    fn default() -> Self {
        Self::classic()
    }
}

impl ClassicRules {
    /// The classic rules: clockwise, capot 250, belote 20, no forced take.
    pub const fn classic() -> Self {
        ClassicRules {
            direction: Direction::Clockwise,
            capot_points: 250,
            belote_points: 20,
            forced_jack: false,
        }
    }

    /// The Moroccan rules (US-225).
    pub const fn moroccan() -> Self {
        ClassicRules {
            direction: Direction::CounterClockwise,
            capot_points: 252,
            belote_points: 20,
            forced_jack: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Difficulty {
    Relaxed,
    Challenging,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    #[serde(rename = "North–South")]
    NorthSouth,
    #[serde(rename = "East–West")]
    EastWest,
}

impl Team {
    pub fn of(seat: Seat) -> Team {
        if seat.is_multiple_of(2) {
            Team::NorthSouth
        } else {
            Team::EastWest
        }
    }

    /// The opposing team.
    pub fn other(self) -> Team {
        match self {
            Team::NorthSouth => Team::EastWest,
            Team::EastWest => Team::NorthSouth,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Team::NorthSouth => "North–South",
            Team::EastWest => "East–West",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_reads_and_writes_as_6() {
        let six: Card = "6S".parse().unwrap();
        assert_eq!(six, Card::new(Rank::Six, Suit::Spades));
        assert_eq!(six.to_string(), "6S");
        assert_eq!(serde_json::to_string(&Rank::Six).unwrap(), "\"SIX\"");
        assert_eq!(Rank::Six.label_hash(), 54);
    }

    #[test]
    fn the_jass_deck_holds_36_cards_and_the_belote_deck_32() {
        assert_eq!(Card::jass_deck().len(), 36);
        assert_eq!(Card::deck().len(), 32);
        assert!(!Card::deck().iter().any(|card| card.rank == Rank::Six));
    }

    #[test]
    fn a_six_sorts_below_the_seven() {
        let cards = sorted(
            vec![
                Card::new(Rank::Seven, Suit::Clubs),
                Card::new(Rank::Six, Suit::Clubs),
            ],
            None,
        );
        assert_eq!(cards[0].rank, Rank::Six);
    }

    fn sorted(mut cards: Vec<Card>, trump: Option<Trump>) -> Vec<Card> {
        cards.sort_by_key(|card| card.display_key(trump));
        cards
    }

    #[test]
    fn orders_normal_suit_from_seven_through_ace() {
        use Rank::*;
        let cards = [Ace, Ten, King, Queen, Jack, Nine, Eight, Seven]
            .map(|rank| Card::new(rank, Suit::Clubs))
            .to_vec();

        let ranks: Vec<Rank> = sorted(cards, None).iter().map(|c| c.rank).collect();

        assert_eq!(ranks, [Seven, Eight, Nine, Jack, Queen, King, Ten, Ace]);
    }

    #[test]
    fn puts_trump_first_and_uses_trump_display_order() {
        use Rank::*;
        let mut cards = vec![Card::new(Ace, Suit::Clubs)];
        cards.extend(
            [Jack, Seven, Nine, Ace, Ten, King, Queen, Eight]
                .map(|rank| Card::new(rank, Suit::Hearts)),
        );

        let sorted = sorted(cards, Some(Trump::Hearts));

        let ranks: Vec<Rank> = sorted.iter().map(|c| c.rank).collect();
        assert_eq!(
            ranks,
            [Seven, Eight, Queen, King, Ten, Ace, Nine, Jack, Ace]
        );
        assert_eq!(sorted.last().unwrap().suit, Suit::Clubs);
    }

    #[test]
    fn direction_walks_the_seats_the_two_ways() {
        // Seats 0..3 are numbered clockwise: clockwise play runs 0,1,2,3; counter-clockwise (Moroccan
        // Belote, US-225) runs 0,3,2,1, so forehand is the dealer's right.
        assert_eq!(Direction::Clockwise.next(0, 4), 1);
        assert_eq!(Direction::Clockwise.prev(0, 4), 3);
        assert_eq!(Direction::CounterClockwise.next(0, 4), 3);
        assert_eq!(Direction::CounterClockwise.prev(0, 4), 1);
        assert_eq!(Direction::CounterClockwise.next(3, 4), 2);
        // A two-seat game runs 0,1 clockwise and 0,1 counter-clockwise as well (mod 2).
        assert_eq!(Direction::CounterClockwise.next(0, 2), 1);
    }

    #[test]
    fn classic_rules_default_to_classic_belote_and_moroccan_sets_the_options() {
        let classic = ClassicRules::default();
        assert_eq!(classic.direction, Direction::Clockwise);
        assert_eq!(classic.capot_points, 250);
        assert_eq!(classic.belote_points, 20);
        assert!(!classic.forced_jack);

        let moroccan = ClassicRules::moroccan();
        assert_eq!(moroccan.direction, Direction::CounterClockwise);
        assert_eq!(moroccan.capot_points, 252);
        assert_eq!(moroccan.belote_points, 20);
        assert!(moroccan.forced_jack);
    }

    #[test]
    fn classic_rules_round_trip_and_default_when_absent() {
        let json = serde_json::to_string(&ClassicRules::moroccan()).unwrap();
        assert_eq!(
            serde_json::from_str::<ClassicRules>(&json).unwrap(),
            ClassicRules::moroccan()
        );
        // A table stored before US-225 has no classicRules field: it reads the default.
        assert_eq!(
            serde_json::from_str::<ClassicRules>("{}").unwrap(),
            ClassicRules::default()
        );
        assert_eq!(
            serde_json::to_value(ClassicRules::default()).unwrap(),
            serde_json::json!({
                "direction": "CLOCKWISE",
                "capotPoints": 250,
                "belotePoints": 20,
                "forcedJack": false,
            })
        );
    }
}
