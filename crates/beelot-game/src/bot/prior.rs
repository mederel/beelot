//! What the auction and the discards say about the hidden hands (US-238): for each other seat and
//! each unseen card, a weight in percent that biases the sampler's deal. 100 is neutral. A weight
//! never reaches zero, so a hand the bias disfavours stays possible: only the voids, the announced
//! cards and the seats' sizes exclude hands, as before.
//!
//! The reading is deliberately mild, since a bid is a noisy signal:
//! - a seat that bid or named the trump holds its strong cards, more so for a high bid;
//! - a seat that passed while its partner was not leading the auction probably lacked the jack of
//!   the trump suit that was then bid;
//! - a seat that coinched holds trump strength;
//! - a seat that threw a card of a plain suit, unable to follow, rarely holds that suit's top cards.

use crate::bidding::{CallType, SeatCall};
use crate::board::PlayView;
use crate::card::{Card, Rank, Seat, Suit, Trump};

const NEUTRAL: u32 = 100;
const FLOOR: u32 = 10;
const CEILING: u32 = 1000;
const STRIDE: usize = 9;

pub(crate) struct Prior {
    weights: [[u32; 4 * STRIDE]; 4],
}

impl Prior {
    /// A prior that reads nothing.
    pub(crate) fn neutral() -> Self {
        Prior {
            weights: [[NEUTRAL; 4 * STRIDE]; 4],
        }
    }

    pub(crate) fn new(view: &PlayView) -> Self {
        let mut prior = Self::neutral();
        prior.read_auction(view);
        prior.read_discards(view);
        prior
    }

    /// The weight, in percent, of the card being in the seat's hand.
    pub(crate) fn weight(&self, seat: Seat, card: Card) -> u32 {
        self.weights[seat][index(card)]
    }

    fn scale(&mut self, seat: Seat, card: Card, percent: u32) {
        let weight = &mut self.weights[seat][index(card)];
        *weight = (*weight * percent / NEUTRAL).clamp(FLOOR, CEILING);
    }

    fn read_auction(&mut self, view: &PlayView) {
        let Some(trump) = view.trump.suit() else {
            return;
        };
        let mut leader: Option<Seat> = None;
        for call in &view.auction {
            if call.seat == view.seat {
                if matches!(call.r#type, CallType::Bid | CallType::Trump) {
                    leader = Some(call.seat);
                }
                continue;
            }
            match call.r#type {
                CallType::Bid | CallType::Trump => {
                    leader = Some(call.seat);
                    self.read_bid(call, trump);
                }
                CallType::Pass => {
                    let behind_partner = leader.is_some_and(|bidder| bidder % 2 == call.seat % 2);
                    if !behind_partner {
                        self.scale(call.seat, Card::new(Rank::Jack, trump), 50);
                        self.scale(call.seat, Card::new(Rank::Nine, trump), 70);
                    }
                }
                CallType::Coinche => {
                    for &(rank, percent) in
                        &[(Rank::Jack, 180), (Rank::Nine, 160), (Rank::Ace, 140)]
                    {
                        self.scale(call.seat, Card::new(rank, trump), percent);
                    }
                }
                _ => {}
            }
        }
    }

    /// A bid in the suit that became the trump: the bidder holds its strong cards, and the more
    /// for a high bid. A bid in another suit says little about the trump.
    fn read_bid(&mut self, call: &SeatCall, trump: Suit) {
        let named = call.trump.and_then(Trump::suit);
        if named.is_some_and(|suit| suit != trump) {
            return;
        }
        let high = call.value >= 100;
        let (top, other) = if high { (350, 200) } else { (250, 150) };
        for rank in [Rank::Jack, Rank::Nine] {
            self.scale(call.seat, Card::new(rank, trump), top);
        }
        for rank in [Rank::Ace, Rank::Ten] {
            self.scale(call.seat, Card::new(rank, trump), other);
        }
        for rank in [Rank::King, Rank::Queen] {
            self.scale(call.seat, Card::new(rank, trump), 130);
        }
    }

    fn read_discards(&mut self, view: &PlayView) {
        for trick in view.tricks.iter().chain([&view.current_trick]) {
            let Some(led) = trick.first().map(|played| played.card.suit) else {
                continue;
            };
            for played in trick {
                let suit = played.card.suit;
                if played.seat == view.seat || suit == led || view.trump.is_trump(suit) {
                    continue;
                }
                for rank in [Rank::Ace, Rank::Ten, Rank::King] {
                    self.scale(played.seat, Card::new(rank, suit), 60);
                }
            }
        }
    }
}

fn index(card: Card) -> usize {
    card.suit.ordinal() * STRIDE + card.rank as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::SeatCard;
    use crate::card::{Direction, Variant};

    fn card(code: &str) -> Card {
        code.parse().unwrap()
    }

    fn call(seat: Seat, r#type: CallType, value: i32, trump: Option<Trump>) -> SeatCall {
        SeatCall {
            seat,
            r#type,
            value,
            trump,
        }
    }

    fn view(auction: Vec<SeatCall>, tricks: Vec<Vec<SeatCard>>) -> PlayView {
        PlayView {
            seat: 0,
            hand: Vec::new(),
            legal_cards: Vec::new(),
            trump: Trump::Spades,
            variant: Variant::Contree,
            contract_value: 80,
            coinched: false,
            declaring_seat: 1,
            tricks,
            current_trick: Vec::new(),
            announcements: false,
            revealed_announcements: Vec::new(),
            players: 4,
            predictions: Vec::new(),
            direction: Direction::Clockwise,
            auction,
        }
    }

    #[test]
    fn no_auction_is_neutral() {
        let prior = Prior::new(&view(Vec::new(), Vec::new()));
        for seat in 0..4 {
            assert_eq!(prior.weight(seat, card("JS")), NEUTRAL);
        }
    }

    #[test]
    fn a_bid_favours_the_strong_trumps_of_the_bidder_only() {
        let auction = vec![call(1, CallType::Bid, 80, Some(Trump::Spades))];
        let prior = Prior::new(&view(auction, Vec::new()));
        assert!(prior.weight(1, card("JS")) > prior.weight(1, card("AS")));
        assert!(prior.weight(1, card("AS")) > prior.weight(1, card("7S")));
        assert_eq!(prior.weight(1, card("7S")), NEUTRAL);
        assert_eq!(prior.weight(1, card("JH")), NEUTRAL);
        assert_eq!(prior.weight(2, card("JS")), NEUTRAL);
    }

    #[test]
    fn a_higher_bid_says_more() {
        let low = Prior::new(&view(
            vec![call(1, CallType::Bid, 80, Some(Trump::Spades))],
            Vec::new(),
        ));
        let high = Prior::new(&view(
            vec![call(1, CallType::Bid, 120, Some(Trump::Spades))],
            Vec::new(),
        ));
        assert!(high.weight(1, card("JS")) > low.weight(1, card("JS")));
    }

    #[test]
    fn a_bid_in_another_suit_says_nothing_of_the_trump() {
        let auction = vec![
            call(3, CallType::Bid, 80, Some(Trump::Hearts)),
            call(1, CallType::Bid, 90, Some(Trump::Spades)),
        ];
        let prior = Prior::new(&view(auction, Vec::new()));
        assert_eq!(prior.weight(3, card("JS")), NEUTRAL);
        assert_eq!(prior.weight(3, card("JH")), NEUTRAL);
    }

    #[test]
    fn a_pass_disfavours_the_jack_unless_it_answers_the_partner() {
        let auction = vec![
            call(1, CallType::Bid, 80, Some(Trump::Spades)),
            call(2, CallType::Pass, 0, None),
            call(3, CallType::Pass, 0, None),
        ];
        let prior = Prior::new(&view(auction, Vec::new()));
        assert!(prior.weight(2, card("JS")) < NEUTRAL);
        // Seat 3 is the declarer's partner, who had nothing to add to the bid.
        assert_eq!(prior.weight(3, card("JS")), NEUTRAL);
    }

    #[test]
    fn a_coinche_favours_the_trump_strength_of_the_coincher() {
        let auction = vec![
            call(1, CallType::Bid, 80, Some(Trump::Spades)),
            call(2, CallType::Coinche, 0, None),
        ];
        let prior = Prior::new(&view(auction, Vec::new()));
        assert!(prior.weight(2, card("JS")) > NEUTRAL);
        assert_eq!(prior.weight(2, card("JH")), NEUTRAL);
    }

    #[test]
    fn a_discard_disfavours_the_top_cards_of_that_suit() {
        let trick = vec![
            SeatCard {
                seat: 0,
                card: card("7H"),
            },
            SeatCard {
                seat: 1,
                card: card("8D"),
            },
        ];
        let prior = Prior::new(&view(Vec::new(), vec![trick]));
        assert!(prior.weight(1, card("AD")) < NEUTRAL);
        assert_eq!(prior.weight(1, card("7D")), NEUTRAL);
        assert_eq!(prior.weight(1, card("AC")), NEUTRAL);
        assert_eq!(prior.weight(2, card("AD")), NEUTRAL);
    }

    #[test]
    fn a_weight_never_reaches_zero() {
        let auction: Vec<SeatCall> = (0..20)
            .map(|_| call(2, CallType::Pass, 0, None))
            .chain([call(1, CallType::Bid, 80, Some(Trump::Spades))])
            .collect();
        let mut prior = Prior::new(&view(auction, Vec::new()));
        for _ in 0..20 {
            prior.scale(2, card("JS"), 10);
        }
        assert_eq!(prior.weight(2, card("JS")), FLOOR);
    }
}
