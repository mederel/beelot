//! The human-like mistakes of the Relaxed bots (US-240). Each one is a typical error a learner makes
//! themselves, made on purpose by switching one rule of the bot off for one move, on a seeded draw:
//! never at random, never an illegal move. The table records the mistake with the move so the round
//! review can name it.

use serde::{Deserialize, Serialize};

use super::BotStrategy;
use super::rule_based::RuleBasedStrategy;
use super::style::Style;
use crate::bidding::{AuctionDecision, AuctionView};
use crate::board::PlayView;
use crate::card::{Card, Variant};
use crate::rng::{RandomSource, SplitMix64};
use crate::rules;

/// A mistake a Relaxed bot makes, serialized as the code the client translates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Mistake {
    /// Plays as if the trumps still out were not counted.
    ForgotTrumpCount,
    /// Spends a trump on a trick its partner already holds.
    TrumpedPartner,
    /// Leads a ten whose ace is still out.
    UnprotectedTen,
    /// Plays low on a trick its partner will win, instead of giving points.
    HeldBackPoints,
    /// Bids or takes on a hand worth less than the bid.
    BidTooHigh,
}

/// One move in every this many that can go wrong goes wrong (tuned in the arena).
pub const MISTAKE_RATE_DENOMINATOR: u64 = 6;

/// The draw of one move: the match's style seed, the seat, the round and the seat's move in the round.
#[derive(Clone, Copy, Debug)]
pub struct Draw {
    pub seed: i64,
    pub seat: usize,
    pub round: u32,
    pub index: u32,
}

impl Draw {
    /// A fixed fold of the four fields into one seed.
    fn mixed(&self) -> i64 {
        let mut mixed = self.seed as u64;
        for part in [
            self.seat as u64,
            u64::from(self.round),
            u64::from(self.index),
        ] {
            mixed = (mixed ^ part.wrapping_add(1)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            mixed ^= mixed >> 29;
        }
        mixed as i64
    }

    /// A generator of its own for each use, so the answers do not depend on each other.
    fn stream(&self, salt: i64) -> SplitMix64 {
        SplitMix64::new(self.mixed() ^ salt)
    }

    /// Whether this move errs, one time in [`MISTAKE_RATE_DENOMINATOR`].
    pub fn errs(&self) -> bool {
        self.stream(1).next_int(MISTAKE_RATE_DENOMINATOR as i32) == 0
    }

    /// Which of `count` possible mistakes this move makes.
    pub fn pick(&self, count: usize) -> usize {
        self.stream(2).next_int(count as i32) as usize
    }

    /// How far under its estimate a bid mistake goes: 10 or 20 points.
    pub fn bid_shortfall(&self) -> i32 {
        10 * (1 + self.stream(3).next_int(2))
    }
}

/// The mistakes of card play, in the order they are looked for.
const CARD_MISTAKES: [Mistake; 4] = [
    Mistake::ForgotTrumpCount,
    Mistake::TrumpedPartner,
    Mistake::UnprotectedTen,
    Mistake::HeldBackPoints,
];

/// The Relaxed bot in a style, which now and then makes one of its mistakes (US-240). Without a draw it plays
/// exactly as the bot it wraps.
pub struct MistakeStrategy {
    base: RuleBasedStrategy,
}

impl MistakeStrategy {
    pub fn new(style: Style) -> Self {
        Self::with_base(
            RuleBasedStrategy::new()
                .with_style(style)
                .with_learned_bidding(),
        )
    }

    /// The same, wrapping the given bot.
    pub fn with_base(base: RuleBasedStrategy) -> Self {
        Self { base }
    }
}

/// Only Classic Belote and Contrée have mistakes.
fn errs_in(variant: Variant) -> bool {
    matches!(variant, Variant::Classic | Variant::Contree)
}

impl BotStrategy for MistakeStrategy {
    fn decide_auction(&self, view: &AuctionView) -> AuctionDecision {
        self.base.decide_auction(view)
    }

    fn choose_card(&self, view: &PlayView) -> Card {
        self.base.choose_card(view)
    }

    fn decide_auction_noted(
        &self,
        view: &AuctionView,
        draw: &Draw,
    ) -> (AuctionDecision, Option<Mistake>) {
        let right = self.base.decide_auction(view);
        if !errs_in(view.variant) || view.players != 4 {
            return (right, None);
        }
        let wrong = self
            .base
            .with_bid_shortfall(draw.bid_shortfall())
            .decide_auction(view);
        let bids = matches!(
            wrong,
            AuctionDecision::Bid { .. } | AuctionDecision::Trump { .. }
        );
        if wrong == right || !bids || !draw.errs() {
            return (right, None);
        }
        (wrong, Some(Mistake::BidTooHigh))
    }

    fn choose_card_noted(&self, view: &PlayView, draw: &Draw) -> (Card, Option<Mistake>) {
        let right = self.base.choose_card(view);
        if !errs_in(view.variant) || view.players != 4 {
            return (right, None);
        }
        let options: Vec<(Mistake, Card)> = CARD_MISTAKES
            .into_iter()
            .filter_map(|mistake| {
                let card = self.base.with_mistake(mistake).choose_card(view);
                let trumped_a_trick = mistake != Mistake::TrumpedPartner
                    || (view.trump.suit_contract() && view.trump.is_trump(card.suit));
                // Holding back points is only a mistake when the card is worth less than the right one.
                let held_back = mistake != Mistake::HeldBackPoints
                    || rules::points(card, view.trump) < rules::points(right, view.trump);
                (card != right && view.legal_cards.contains(&card) && trumped_a_trick && held_back)
                    .then_some((mistake, card))
            })
            .collect();
        if options.is_empty() || !draw.errs() {
            return (right, None);
        }
        let (mistake, card) = options[draw.pick(options.len())];
        (card, Some(mistake))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::bidding::BiddingState;
    use crate::board::{GameBoard, PlayView, SeatCard};
    use crate::bot::BotStrategy;
    use crate::bot::strategies;
    use crate::bot::style::Style;
    use crate::bot::turns::take_auction_turn;
    use crate::card::{Card, Difficulty, Direction, Seat, Suit, Trump, Variant};
    use crate::rng::SplitMix64;
    use crate::rules;

    fn card(code: &str) -> Card {
        code.parse().unwrap()
    }

    fn cards(codes: &str) -> Vec<Card> {
        codes.split_whitespace().map(card).collect()
    }

    /// A Classic round at hearts: the bot at `seat` holds `hand`, `trick` lists the cards on the table.
    fn view(seat: Seat, declaring_seat: Seat, hand: &str, trick: &[(Seat, &str)]) -> PlayView {
        let hand = cards(hand);
        let current_trick: Vec<SeatCard> = trick
            .iter()
            .map(|&(seat, code)| SeatCard {
                seat,
                card: card(code),
            })
            .collect();
        let played: Vec<Card> = current_trick.iter().map(|played| played.card).collect();
        PlayView {
            seat,
            legal_cards: rules::legal_cards(&hand, &played, Trump::Hearts),
            hand,
            trump: Trump::Hearts,
            variant: Variant::Classic,
            contract_value: 0,
            coinched: false,
            declaring_seat,
            tricks: Vec::new(),
            current_trick,
            announcements: false,
            revealed_announcements: Vec::new(),
            players: 4,
            predictions: Vec::new(),
            direction: Direction::Clockwise,
            auction: Vec::new(),
        }
    }

    fn relaxed() -> MistakeStrategy {
        MistakeStrategy::new(Style::Balanced)
    }

    fn plain(view: &PlayView) -> Card {
        strategies::for_difficulty(Difficulty::Relaxed).choose_card(view)
    }

    #[test]
    fn trumped_partner_spends_a_trump_on_the_partners_trick() {
        let view = view(0, 0, "8H 9C", &[(2, "AS"), (3, "7S")]);
        assert_eq!(plain(&view), card("9C"));
        assert_eq!(
            relaxed().choose_card_noted(&view, &Draw::always()),
            (card("8H"), Some(Mistake::TrumpedPartner))
        );
    }

    #[test]
    fn unprotected_ten_leads_a_ten_whose_ace_is_out() {
        let view = view(0, 1, "10C 9D 7H 8S", &[]);
        assert_ne!(plain(&view), card("10C"));
        assert_eq!(
            relaxed().choose_card_noted(&view, &Draw::always()),
            (card("10C"), Some(Mistake::UnprotectedTen))
        );
    }

    #[test]
    fn held_back_points_plays_low_on_the_partners_trick() {
        let view = view(0, 1, "KD 8C", &[(1, "7S"), (2, "AS"), (3, "8S")]);
        assert_eq!(plain(&view), card("KD"));
        assert_eq!(
            relaxed().choose_card_noted(&view, &Draw::always()),
            (card("8C"), Some(Mistake::HeldBackPoints))
        );
    }

    #[test]
    fn forgot_trump_count_stops_drawing_trumps_the_opponents_still_hold() {
        let view = view(0, 0, "JH 7C 8D 9S", &[]);
        assert_eq!(plain(&view), card("JH"));
        let (card_played, mistake) = relaxed().choose_card_noted(&view, &Draw::always());
        assert_ne!(card_played, card("JH"));
        assert_eq!(mistake, Some(Mistake::ForgotTrumpCount));
    }

    #[test]
    fn a_bid_mistake_still_bids_too_high_with_the_learned_evaluation() {
        // All trumps is worth 5 points less than the margin asks.
        let edge = Style::Balanced.learned_margin() - 5.0;
        let model = crate::bot::bid_model::test_linear(&[(33, edge as f32)], 0.0);
        let bidding = BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(1)));
        let mut view = bidding.auction_view(bidding.active_seat());
        view.hand = cards("JC 9C AC JS 9S AS 7H 8D");
        view.all_trumps = true;
        let strategy = MistakeStrategy::with_base(RuleBasedStrategy::new().with_bid_model(model));
        assert_eq!(strategy.decide_auction(&view), AuctionDecision::Pass);
        let (decision, mistake) = strategy.decide_auction_noted(&view, &Draw::always());
        assert!(
            matches!(decision, AuctionDecision::Bid { .. }),
            "{decision:?}"
        );
        assert_eq!(mistake, Some(Mistake::BidTooHigh));
    }

    fn classic_view(round: i32, upturned: &str, hand: &str) -> AuctionView {
        let bidding = BiddingState::new(Variant::Classic, 3, Box::new(SplitMix64::new(1)));
        let mut view = bidding.auction_view(bidding.active_seat());
        view.hand = cards(hand);
        view.upturned_card = Some(card(upturned));
        view.round = round;
        view
    }

    #[test]
    fn bid_too_high_takes_a_hand_below_the_threshold() {
        let view = classic_view(1, "7S", "JS 8C 7H 8H 9C");
        assert_eq!(relaxed().decide_auction(&view), AuctionDecision::Pass);
        assert_eq!(
            relaxed().decide_auction_noted(&view, &Draw::always()),
            (
                AuctionDecision::Trump { suit: Suit::Spades },
                Some(Mistake::BidTooHigh)
            )
        );
    }

    #[test]
    fn bid_too_high_bids_above_the_estimate() {
        let mut found = 0;
        for seed in 0..200 {
            let bidding = BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(seed)));
            let view = bidding.auction_view(bidding.active_seat());
            let right = relaxed().decide_auction(&view);
            let (decision, mistake) = relaxed().decide_auction_noted(&view, &Draw::always());
            if mistake.is_none() {
                assert_eq!(decision, right, "seed {seed}");
                continue;
            }
            found += 1;
            assert_eq!(mistake, Some(Mistake::BidTooHigh));
            let AuctionDecision::Bid { value, .. } = decision else {
                panic!("seed {seed}: {decision:?}");
            };
            assert!(value >= 80 && value > view.highest_bid, "seed {seed}");
            if let AuctionDecision::Bid {
                value: right_value, ..
            } = right
            {
                assert!(value > right_value, "seed {seed}");
            }
        }
        assert!(found > 10, "{found}");
    }

    #[test]
    fn no_bid_mistake_when_the_draw_says_no_or_the_variant_has_none() {
        let view = classic_view(1, "7S", "JS 8C 7H 8H 9C");
        assert_eq!(
            relaxed().decide_auction_noted(&view, &Draw::never()).1,
            None
        );
        let mut other = view.clone();
        other.variant = Variant::Bulgarian;
        assert_eq!(
            relaxed().decide_auction_noted(&other, &Draw::always()).1,
            None
        );
    }

    #[test]
    fn no_mistake_when_the_move_is_unchanged() {
        let view = view(0, 1, "7D 8C", &[(2, "AS"), (3, "7S")]);
        assert_eq!(
            relaxed().choose_card_noted(&view, &Draw::always()),
            (plain(&view), None)
        );
    }

    #[test]
    fn no_mistake_when_the_draw_says_no() {
        let view = view(0, 1, "8H 9C", &[(2, "AS"), (3, "7S")]);
        assert_eq!(
            relaxed().choose_card_noted(&view, &Draw::never()),
            (plain(&view), None)
        );
    }

    #[test]
    fn other_variants_never_err() {
        let mut view = view(0, 1, "8H 9C", &[(2, "AS"), (3, "7S")]);
        view.variant = Variant::Klaberjass;
        assert_eq!(relaxed().choose_card_noted(&view, &Draw::always()).1, None);
    }

    #[test]
    fn plain_methods_equal_the_relaxed_bot() {
        let view = view(0, 1, "8H 9C", &[(2, "AS"), (3, "7S")]);
        assert_eq!(relaxed().choose_card(&view), plain(&view));
    }

    #[test]
    fn random_deals_never_give_an_illegal_card() {
        let bot = relaxed();
        let mut mistakes = 0;
        for seed in 0..300 {
            let mut bidding =
                BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(seed)));
            while bidding.completed_board().is_none() {
                take_auction_turn(&mut bidding, &bot).unwrap();
            }
            let mut board: GameBoard = bidding.into_board().unwrap();
            while board.round_result().is_none() {
                if board.reviewing_completed_trick() {
                    board.continue_after_trick().unwrap();
                    continue;
                }
                let seat = board.active_seat();
                let view = board.play_view(seat);
                let (played, mistake) = bot.choose_card_noted(&view, &Draw::always());
                assert!(view.legal_cards.contains(&played), "seed {seed}");
                if mistake.is_some() {
                    mistakes += 1;
                    assert_ne!(played, plain(&view), "seed {seed}");
                }
                board.play(seat, played, true).unwrap();
            }
        }
        assert!(mistakes > 100, "{mistakes}");
    }

    impl Draw {
        /// A draw that errs.
        pub(super) fn always() -> Draw {
            (0..).map(draw).find(Draw::errs).unwrap()
        }

        /// A draw that does not err.
        pub(super) fn never() -> Draw {
            (0..).map(draw).find(|draw| !draw.errs()).unwrap()
        }
    }

    fn draw(index: u32) -> Draw {
        Draw {
            seed: 42,
            seat: 1,
            round: 2,
            index,
        }
    }

    #[test]
    fn draw_is_deterministic() {
        assert_eq!(draw(5).errs(), draw(5).errs());
        assert_eq!(draw(5).pick(4), draw(5).pick(4));
        assert_eq!(draw(5).bid_shortfall(), draw(5).bid_shortfall());
    }

    #[test]
    fn errs_about_one_in_six() {
        let errs = (0..6000).filter(|&index| draw(index).errs()).count();
        assert!((850..=1150).contains(&errs), "{errs}");
    }

    #[test]
    fn pick_stays_in_range() {
        for count in 1..=5 {
            assert!((0..200).all(|index| draw(index).pick(count) < count));
        }
    }

    #[test]
    fn bid_shortfall_is_ten_or_twenty() {
        assert!((0..200).all(|index| matches!(draw(index).bid_shortfall(), 10 | 20)));
        assert!((0..200).any(|index| draw(index).bid_shortfall() == 10));
        assert!((0..200).any(|index| draw(index).bid_shortfall() == 20));
    }

    #[test]
    fn codes_serialize_screaming_snake_case() {
        assert_eq!(
            serde_json::to_string(&Mistake::BidTooHigh).unwrap(),
            "\"BID_TOO_HIGH\""
        );
        assert_eq!(
            serde_json::to_string(&Mistake::ForgotTrumpCount).unwrap(),
            "\"FORGOT_TRUMP_COUNT\""
        );
    }
}
