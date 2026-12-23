//! A finished round kept as a record, and the "what if" of one of its cards (US-234). The record holds the tricks alone:
//! every hand is the cards its seat played, so it carries the deal and nothing about the players.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::board::{PlayView, SeatCard};
use crate::bot::BotStrategy;
use crate::card::{Card, Direction, Seat, Trump, Variant};
use crate::rules;

const SEATS: usize = 4;
const TRICKS: usize = 8;
/// The points of the last trick (dix de der).
const LAST_TRICK_POINTS: i32 = 10;

/// A finished four-seat round: the tricks in play order, each in the order its cards were played, the first being the lead.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandRecord {
    pub variant: Variant,
    pub trump: Trump,
    pub declarer: Seat,
    #[serde(default)]
    pub direction: Direction,
    pub tricks: Vec<Vec<SeatCard>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// The variant has no replay (`Variant::has_hints` is false).
    Unsupported,
    /// The record is not a complete round played by the rules.
    Invalid,
    /// There is no card at this place of the round.
    NoSuchCard,
    /// The card is not one of the seat's legal cards at that moment.
    IllegalCard,
}

/// One trick of a replay, with its winner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayedTrick {
    pub cards: Vec<SeatCard>,
    pub winner: Seat,
}

/// Card points of each team; announcements and belote are not counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardPoints {
    pub north_south: i32,
    pub east_west: i32,
}

/// The round with another card played at one place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatIf {
    pub tricks: Vec<ReplayedTrick>,
    pub points: CardPoints,
    pub original: CardPoints,
    /// Always false: the points are those of the cards.
    pub announcements: bool,
}

/// The tricks of a round with their winners and the card points, played by the rules.
struct Played {
    tricks: Vec<ReplayedTrick>,
    points: CardPoints,
}

fn hand_of(tricks: &[Vec<SeatCard>], from: usize, seat: Seat) -> Vec<Card> {
    tricks[from..]
        .iter()
        .flatten()
        .filter(|played| played.seat == seat)
        .map(|played| played.card)
        .collect()
}

fn winner_of(cards: &[SeatCard], trump: Trump) -> Seat {
    let on_table: Vec<Card> = cards.iter().map(|played| played.card).collect();
    cards[rules::winning_index(&on_table, trump)].seat
}

fn add_points(points: &mut CardPoints, winner: Seat, amount: i32) {
    if winner.is_multiple_of(2) {
        points.north_south += amount;
    } else {
        points.east_west += amount;
    }
}

impl HandRecord {
    /// Plays the record through, refusing what is not a complete legal round.
    fn play_through(&self) -> Result<Played, ReplayError> {
        if !self.variant.has_hints() {
            return Err(ReplayError::Unsupported);
        }
        if self.tricks.len() != TRICKS || self.tricks.iter().any(|trick| trick.len() != SEATS) {
            return Err(ReplayError::Invalid);
        }
        let mut seen = HashSet::new();
        if !self
            .tricks
            .iter()
            .flatten()
            .all(|played| played.seat < SEATS && seen.insert(played.card))
        {
            return Err(ReplayError::Invalid);
        }
        let mut leader = self.tricks[0][0].seat;
        let mut points = CardPoints {
            north_south: 0,
            east_west: 0,
        };
        let mut tricks = Vec::new();
        for (index, trick) in self.tricks.iter().enumerate() {
            let mut on_table: Vec<Card> = Vec::new();
            let mut seat = leader;
            for played in trick {
                let hand = hand_of(&self.tricks, index, played.seat);
                if played.seat != seat
                    || !rules::legal_cards(&hand, &on_table, self.trump).contains(&played.card)
                {
                    return Err(ReplayError::Invalid);
                }
                on_table.push(played.card);
                seat = self.direction.next(seat, SEATS);
            }
            let winner = winner_of(trick, self.trump);
            let worth: i32 = on_table
                .iter()
                .map(|card| rules::points(*card, self.trump))
                .sum();
            let bonus = if index == TRICKS - 1 {
                LAST_TRICK_POINTS
            } else {
                0
            };
            add_points(&mut points, winner, worth + bonus);
            tricks.push(ReplayedTrick {
                cards: trick.clone(),
                winner,
            });
            leader = winner;
        }
        Ok(Played { tricks, points })
    }

    /// Checks that the record is a complete round, played by the rules.
    pub fn validate(&self) -> Result<(), ReplayError> {
        self.play_through().map(|_| ())
    }

    /// The tricks with their winners and the card points of each team.
    pub fn replay(&self) -> Result<(Vec<ReplayedTrick>, CardPoints), ReplayError> {
        self.play_through()
            .map(|played| (played.tricks, played.points))
    }

    /// The round if `card` had been played at place `position` of trick `trick`, the bots of `strategy` playing every
    /// card after it. The cards before it stay as they were.
    pub fn what_if(
        &self,
        trick: usize,
        position: usize,
        card: Card,
        strategy: &dyn BotStrategy,
    ) -> Result<WhatIf, ReplayError> {
        let original = self.play_through()?;
        let played = *self
            .tricks
            .get(trick)
            .and_then(|cards| cards.get(position))
            .ok_or(ReplayError::NoSuchCard)?;
        let hand = hand_of(&self.tricks, trick, played.seat);
        let before: Vec<Card> = self.tricks[trick][..position]
            .iter()
            .map(|earlier| earlier.card)
            .collect();
        if !rules::legal_cards(&hand, &before, self.trump).contains(&card) {
            return Err(ReplayError::IllegalCard);
        }
        // The hands as they were when the changed card was played; the new card takes the place of the old one.
        let mut hands: [Vec<Card>; SEATS] =
            std::array::from_fn(|seat| hand_of(&self.tricks, trick, seat));
        for earlier in &self.tricks[trick][..position] {
            hands[earlier.seat].retain(|held| *held != earlier.card);
        }
        let mut tricks: Vec<Vec<SeatCard>> = self.tricks[..trick].to_vec();
        let mut current: Vec<SeatCard> = self.tricks[trick][..position].to_vec();
        let mut points = CardPoints {
            north_south: 0,
            east_west: 0,
        };
        for (index, done) in original.tricks[..trick].iter().enumerate() {
            let worth: i32 = done
                .cards
                .iter()
                .map(|played| rules::points(played.card, self.trump))
                .sum();
            let bonus = if index == TRICKS - 1 {
                LAST_TRICK_POINTS
            } else {
                0
            };
            add_points(&mut points, done.winner, worth + bonus);
        }
        let mut forced = Some(SeatCard {
            seat: played.seat,
            card,
        });
        let mut seat = played.seat;
        let mut replayed: Vec<ReplayedTrick> = original.tricks[..trick].to_vec();
        loop {
            let chosen = match forced.take() {
                Some(card) => card.card,
                None => {
                    let on_table: Vec<Card> = current.iter().map(|c| c.card).collect();
                    let view = PlayView {
                        seat,
                        hand: hands[seat].clone(),
                        legal_cards: rules::legal_cards(&hands[seat], &on_table, self.trump),
                        trump: self.trump,
                        variant: self.variant,
                        contract_value: 0,
                        coinched: false,
                        declaring_seat: self.declarer,
                        tricks: tricks.clone(),
                        current_trick: current.clone(),
                        announcements: false,
                        revealed_announcements: Vec::new(),
                        players: SEATS,
                        predictions: Vec::new(),
                        direction: self.direction,
                        auction: Vec::new(),
                    };
                    strategy.choose_card(&view)
                }
            };
            hands[seat].retain(|held| *held != chosen);
            current.push(SeatCard { seat, card: chosen });
            if current.len() == SEATS {
                let winner = winner_of(&current, self.trump);
                let worth: i32 = current
                    .iter()
                    .map(|c| rules::points(c.card, self.trump))
                    .sum();
                let bonus = if tricks.len() == TRICKS - 1 {
                    LAST_TRICK_POINTS
                } else {
                    0
                };
                add_points(&mut points, winner, worth + bonus);
                replayed.push(ReplayedTrick {
                    cards: current.clone(),
                    winner,
                });
                tricks.push(std::mem::take(&mut current));
                if tricks.len() == TRICKS {
                    break;
                }
                seat = winner;
            } else {
                seat = self.direction.next(seat, SEATS);
            }
        }
        Ok(WhatIf {
            tricks: replayed,
            points,
            original: original.points,
            announcements: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::strategies::for_tables;
    use crate::card::{Rank, Suit};

    /// A round played by always taking the first legal card, from a fixed shuffle.
    fn record() -> HandRecord {
        let mut rng = crate::rng::SplitMix64::new(7);
        let mut cards: Vec<Card> = Suit::ALL
            .iter()
            .flat_map(|&suit| Rank::ALL.iter().map(move |&rank| Card { rank, suit }))
            .collect();
        crate::rng::shuffle(&mut cards, &mut rng);
        let mut hands: [Vec<Card>; SEATS] =
            std::array::from_fn(|seat| cards[seat * TRICKS..(seat + 1) * TRICKS].to_vec());
        let trump = Trump::from(hands[0][0].suit);
        let mut leader = 0;
        let mut tricks = Vec::new();
        for _ in 0..TRICKS {
            let mut on_table: Vec<Card> = Vec::new();
            let mut trick = Vec::new();
            let mut seat = leader;
            for _ in 0..SEATS {
                let card = rules::legal_cards(&hands[seat], &on_table, trump)[0];
                hands[seat].retain(|held| *held != card);
                on_table.push(card);
                trick.push(SeatCard { seat, card });
                seat = (seat + 1) % SEATS;
            }
            leader = winner_of(&trick, trump);
            tricks.push(trick);
        }
        HandRecord {
            variant: Variant::Classic,
            trump,
            declarer: 0,
            direction: Direction::Clockwise,
            tricks,
        }
    }

    #[test]
    fn a_round_played_by_the_rules_is_valid_and_scores_every_point() {
        let (tricks, points) = record().replay().unwrap();
        assert_eq!(tricks.len(), TRICKS);
        assert_eq!(points.north_south + points.east_west, 162);
    }

    #[test]
    fn a_repeated_card_or_a_missing_trick_is_refused() {
        let mut repeated = record();
        repeated.tricks[1][0].card = repeated.tricks[0][0].card;
        assert_eq!(repeated.validate(), Err(ReplayError::Invalid));
        let mut short = record();
        short.tricks.pop();
        assert_eq!(short.validate(), Err(ReplayError::Invalid));
    }

    #[test]
    fn a_variant_without_hints_has_no_replay() {
        let mut other = record();
        other.variant = Variant::Schieber;
        assert_eq!(other.validate(), Err(ReplayError::Unsupported));
    }

    #[test]
    fn playing_the_same_card_gives_the_same_round_when_the_bots_agree() {
        let record = record();
        let last = &record.tricks[TRICKS - 1];
        let card = last[0].card;
        let what_if = record.what_if(TRICKS - 1, 0, card, for_tables()).unwrap();
        assert_eq!(what_if.points, what_if.original);
        assert_eq!(what_if.tricks.len(), TRICKS);
    }

    #[test]
    fn another_card_keeps_the_tricks_before_it() {
        let record = record();
        // Find a place where the seat had a second legal card.
        for (trick, cards) in record.tricks.iter().enumerate() {
            for (position, played) in cards.iter().enumerate() {
                let hand = hand_of(&record.tricks, trick, played.seat);
                let before: Vec<Card> = cards[..position].iter().map(|c| c.card).collect();
                let legal = rules::legal_cards(&hand, &before, record.trump);
                if let Some(other) = legal.iter().find(|card| **card != played.card) {
                    let what_if = record
                        .what_if(trick, position, *other, for_tables())
                        .unwrap();
                    assert_eq!(what_if.tricks.len(), TRICKS);
                    for index in 0..trick {
                        assert_eq!(what_if.tricks[index].cards, record.tricks[index]);
                    }
                    assert_eq!(what_if.tricks[trick].cards[position].card, *other);
                    let total = what_if.points.north_south + what_if.points.east_west;
                    assert_eq!(total, 162);
                    return;
                }
            }
        }
        panic!("the round has no place with a choice");
    }

    #[test]
    fn an_illegal_card_or_a_missing_place_is_refused() {
        let record = record();
        let foreign = record.tricks[0][1].card;
        assert_eq!(
            record.what_if(0, 0, foreign, for_tables()).unwrap_err(),
            ReplayError::IllegalCard
        );
        assert_eq!(
            record.what_if(9, 0, foreign, for_tables()).unwrap_err(),
            ReplayError::NoSuchCard
        );
    }
}
