//! Coiffeur Jass (US-221): each team plays the ten contracts of its slate once. A cell names the contract and its
//! multiplier; a play is what the declarer chooses to play in it (the start order of Slalom and Gustav, the contract a
//! joker plays). Slalom and Gustav change the mode from trick to trick, so the board asks [`CoiffeurPlay::mode`] for
//! each trick and the Jass rules (`jass.rs`) see an ordinary [`Trump`].

use serde::{Deserialize, Serialize};

use crate::card::{Suit, Team, Trump};

/// The ten cells of a team's slate, in slate order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CoiffeurCell {
    Spades,
    Clubs,
    Diamonds,
    Hearts,
    Obenabe,
    Undenufe,
    Slalom,
    Gustav,
    Joker1,
    Joker2,
}

impl CoiffeurCell {
    pub const ALL: [CoiffeurCell; 10] = [
        CoiffeurCell::Spades,
        CoiffeurCell::Clubs,
        CoiffeurCell::Diamonds,
        CoiffeurCell::Hearts,
        CoiffeurCell::Obenabe,
        CoiffeurCell::Undenufe,
        CoiffeurCell::Slalom,
        CoiffeurCell::Gustav,
        CoiffeurCell::Joker1,
        CoiffeurCell::Joker2,
    ];

    /// What the cell multiplies the choosing team's points by: 1 for spades up to 10 for the second joker.
    pub fn multiplier(self) -> i32 {
        self.index() as i32 + 1
    }

    /// The cell's position in the slate, 0 to 9.
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|cell| *cell == self)
            .expect("every cell is in ALL")
    }

    pub fn is_joker(self) -> bool {
        matches!(self, CoiffeurCell::Joker1 | CoiffeurCell::Joker2)
    }
}

/// The order of a no-trump trick: Obenabe (Ace high) or Undenufe (Six high).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Order {
    TopDown,
    BottomUp,
}

impl Order {
    fn mode(self) -> Trump {
        match self {
            Order::TopDown => Trump::NoTrumps,
            Order::BottomUp => Trump::BottomUp,
        }
    }

    fn other(self) -> Order {
        match self {
            Order::TopDown => Order::BottomUp,
            Order::BottomUp => Order::TopDown,
        }
    }
}

/// What the declarer plays in a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CoiffeurPlay {
    Suit {
        suit: Suit,
    },
    Obenabe,
    Undenufe,
    /// The tricks alternate between the two orders, starting with `first`.
    Slalom {
        first: Order,
    },
    /// Tricks 1 to 5 in `first`, tricks 6 to 9 in the other order.
    Gustav {
        first: Order,
    },
}

/// The tricks a Gustav plays in its first order.
const GUSTAV_FIRST_TRICKS: usize = 5;

impl CoiffeurPlay {
    /// The mode of the trick `trick` (0-based).
    pub fn mode(self, trick: usize) -> Trump {
        match self {
            CoiffeurPlay::Suit { suit } => Trump::from(suit),
            CoiffeurPlay::Obenabe => Trump::NoTrumps,
            CoiffeurPlay::Undenufe => Trump::BottomUp,
            CoiffeurPlay::Slalom { first } if trick.is_multiple_of(2) => first.mode(),
            CoiffeurPlay::Slalom { first } => first.other().mode(),
            CoiffeurPlay::Gustav { first } if trick < GUSTAV_FIRST_TRICKS => first.mode(),
            CoiffeurPlay::Gustav { first } => first.other().mode(),
        }
    }
}

/// A cell and what is played in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CoiffeurChoice {
    pub cell: CoiffeurCell,
    pub play: CoiffeurPlay,
}

impl CoiffeurChoice {
    /// Whether the play is the cell's contract; a joker plays any contract.
    pub fn fits(&self) -> bool {
        match (self.cell, self.play) {
            (cell, _) if cell.is_joker() => true,
            (CoiffeurCell::Spades, CoiffeurPlay::Suit { suit }) => suit == Suit::Spades,
            (CoiffeurCell::Clubs, CoiffeurPlay::Suit { suit }) => suit == Suit::Clubs,
            (CoiffeurCell::Diamonds, CoiffeurPlay::Suit { suit }) => suit == Suit::Diamonds,
            (CoiffeurCell::Hearts, CoiffeurPlay::Suit { suit }) => suit == Suit::Hearts,
            (CoiffeurCell::Obenabe, CoiffeurPlay::Obenabe)
            | (CoiffeurCell::Undenufe, CoiffeurPlay::Undenufe)
            | (CoiffeurCell::Slalom, CoiffeurPlay::Slalom { .. })
            | (CoiffeurCell::Gustav, CoiffeurPlay::Gustav { .. }) => true,
            _ => false,
        }
    }
}

/// Both teams' slates: each cell's score once played. Built from a match's rounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoiffeurSlate {
    /// North–South's cells, then East–West's, in [`CoiffeurCell::ALL`] order.
    pub cells: [[Option<i32>; 10]; 2],
}

impl CoiffeurSlate {
    fn team_index(team: Team) -> usize {
        match team {
            Team::NorthSouth => 0,
            Team::EastWest => 1,
        }
    }

    pub fn score(&self, team: Team, cell: CoiffeurCell) -> Option<i32> {
        self.cells[Self::team_index(team)][cell.index()]
    }

    pub fn fill(&mut self, team: Team, cell: CoiffeurCell, score: i32) {
        self.cells[Self::team_index(team)][cell.index()] = Some(score);
    }

    /// The cells the team has still to play.
    pub fn open(&self, team: Team) -> Vec<CoiffeurCell> {
        CoiffeurCell::ALL
            .into_iter()
            .filter(|cell| self.score(team, *cell).is_none())
            .collect()
    }

    pub fn is_full(&self, team: Team) -> bool {
        self.open(team).is_empty()
    }

    pub fn total(&self, team: Team) -> i32 {
        self.cells[Self::team_index(team)].iter().flatten().sum()
    }

    /// How many cells both teams have filled.
    pub fn filled(&self) -> usize {
        self.cells.iter().flatten().flatten().count()
    }
}
