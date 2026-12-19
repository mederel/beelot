//! The Challenging bot (US-056). It bids like the rule-based bot. To choose a card, it samples
//! deals of the cards it has not seen, consistent with its own hand, the cards played and the
//! voids shown; solves each sample for every legal card with the double-dummy solver; and plays
//! the card with the best average score (Perfect Information Monte Carlo). Early in the round,
//! where solving a sample takes too long, it plays like the rule-based bot.
//!
//! A strategy may be shared between tables: each decision draws its samples from a generator
//! seeded by the strategy's seed and the bot's view, so the same view gives the same card as long
//! as the time budget does not cut the search short, and it borrows a solver from a pool.
//!
//! A styled bot (US-239) bids with its style's margins and ranks the cards by their average score
//! plus its risk weight times the spread of their scores.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::BotStrategy;
use super::bid_model::BidModel;
use super::bid_rollout;
use super::load::{self, Decision, DecisionKind, Search};
use super::memory::CardMemory;
use super::prior::Prior;
use super::rule_based::{RuleBasedStrategy, holds, keeping_trumps_in_defence, plain_ten};
use super::solver::{DoubleDummySolver, Position};
use super::style::Style;
use crate::bidding::{AuctionDecision, AuctionView};
use crate::board::{PlayView, SeatCard};
use crate::card::{Card, Rank, Seat, Suit, Variant};
use crate::rng::{RandomSource, SplitMix64};
use crate::rules;
use crate::scoring::{self, Declaration, Totals};

pub const DEFAULT_BUDGET: Duration = Duration::from_millis(200);
pub const DEFAULT_SAMPLES: usize = 50;
pub const DEFAULT_FIRST_SEARCHED_TRICK: usize = 3;
/// Under load (US-242) a card is never searched on fewer samples than this.
pub const MIN_LOADED_SAMPLES: usize = 10;
/// Samples per Contrée bid (US-237).
pub const DEFAULT_BID_SAMPLES: usize = 400;
const DEAL_ATTEMPTS: usize = 50;
const GOLDEN_GAMMA: i64 = 0x9E3779B97F4A7C15_u64 as i64;

/// Solvers not in use, shared by every strategy: each holds 12 MiB of tables.
static SOLVERS: Mutex<Vec<DoubleDummySolver>> = Mutex::new(Vec::new());

pub struct SamplingStrategy {
    /// The bot's own calls, coinche and early play, in its style.
    rules: RuleBasedStrategy,
    /// The players inside the bid rollouts, always balanced.
    rollout_rules: RuleBasedStrategy,
    style: Style,
    seed: i64,
    samples: usize,
    /// `None` searches every sample, however long it takes.
    budget: Option<Duration>,
    first_searched_trick: usize,
    /// How many sampled deals a Contrée bid is rolled out on; 0 bids by the rules.
    bid_samples: usize,
    /// Whether the samples follow what the auction and the discards reveal (US-238).
    inference: bool,
    /// The learned bid evaluation (US-241): ranks the contracts, joins the rollouts' mean and
    /// bids alone when the time leaves too few samples.
    bid_model: Option<&'static BidModel>,
}

impl SamplingStrategy {
    /// 50 samples per card, within 200 ms, from the third trick onwards.
    pub fn new(seed: i64) -> Self {
        Self::with_settings(
            seed,
            DEFAULT_SAMPLES,
            Some(DEFAULT_BUDGET),
            DEFAULT_FIRST_SEARCHED_TRICK,
        )
    }

    /// A strategy that solves up to the given number of samples per card, within the time budget
    /// if any, from the given trick (numbered from 1) onwards.
    pub fn with_settings(
        seed: i64,
        samples: usize,
        budget: Option<Duration>,
        first_searched_trick: usize,
    ) -> Self {
        assert!(samples >= 1, "A bot needs at least one sample.");
        Self {
            rules: RuleBasedStrategy::new(),
            rollout_rules: RuleBasedStrategy::new(),
            style: Style::Balanced,
            seed,
            samples,
            budget,
            first_searched_trick,
            bid_samples: DEFAULT_BID_SAMPLES,
            inference: true,
            bid_model: None,
        }
    }

    /// The same strategy playing the given style (US-239).
    pub fn with_style(mut self, style: Style) -> Self {
        self.rules = RuleBasedStrategy::new()
            .with_style(style)
            .with_coinche_margin(style.search_coinche_margin());
        self.style = style;
        self
    }

    /// Whether the samples are biased toward the hands the auction and the discards imply; on by
    /// default. Off, they are only consistent with the cards played and the voids shown, which is
    /// how the arena's `no-inference` bot measures the bias.
    pub fn with_inference(mut self, inference: bool) -> Self {
        self.inference = inference;
        self
    }

    /// The same strategy bidding with the given learned evaluation (US-241); a model that does
    /// not fit the inputs is not used.
    pub fn with_bid_model(mut self, model: &'static BidModel) -> Self {
        self.bid_model = model.fits().then_some(model);
        self
    }

    /// Whether the strategy bids with a learned evaluation.
    pub fn learned_bidding(&self) -> bool {
        self.bid_model.is_some()
    }

    /// The same, bidding by the rollouts alone, as the Challenging bot did before US-241.
    pub fn without_learned_bidding(mut self) -> Self {
        self.bid_model = None;
        self
    }

    /// The same, with the model embedded in the binary, if it is usable.
    pub fn with_learned_bidding(mut self) -> Self {
        self.bid_model = BidModel::embedded();
        self
    }

    /// The same strategy with the given number of sampled deals per Contrée bid; 0 bids by the
    /// rules, as the Challenging bot did before US-237.
    pub fn with_bid_samples(mut self, bid_samples: usize) -> Self {
        self.bid_samples = bid_samples;
        self
    }

    /// In Contrée, bids the contract that scores best on average over sampled deals played out
    /// by the rules (US-237); it falls back on the rules when the time budget leaves too few
    /// samples, and for supporting its partner and for the coinche.
    fn bid(&self, view: &AuctionView) -> AuctionDecision {
        let rule = self.rules.decide_auction(view);
        if self.bid_samples == 0
            || view.variant != Variant::Contree
            || view.players != 4
            || view.partner_holds_contract()
        {
            return rule;
        }
        let started = Instant::now();
        let search = Search::begin();
        let samples = search.samples(self.bid_samples, bid_rollout::MIN_SAMPLES);
        let deadline = self.budget.and_then(|budget| started.checked_add(budget));
        let mut random = SplitMix64::new(self.seed ^ auction_fingerprint(view));
        let margin = match self.bid_model {
            Some(_) => self.style.learned_margin(),
            None => self.style.rollout_margin(),
        };
        let (best, used) = bid_rollout::best_bid_counted(
            view,
            &self.rollout_rules,
            samples,
            deadline,
            &mut random,
            margin,
            self.bid_model,
        );
        load::observe(&Decision {
            kind: DecisionKind::Bid,
            elapsed: started.elapsed(),
            samples: used,
            full_samples: self.bid_samples,
            searching: search.searching,
        });
        drop(search);
        match best {
            Some(Some(choice)) => AuctionDecision::Bid {
                value: choice.value,
                trump: choice.trump,
            },
            Some(None) => self.rules.coinche_or_pass(view),
            // Too little time for rollouts: the model alone, or else the rules.
            None => match self.bid_model {
                Some(model) => self.rules.with_bid_model(model).decide_auction(view),
                None => rule,
            },
        }
    }

    fn search(
        &self,
        view: &PlayView,
        legal: &[Card],
        solver: &mut DoubleDummySolver,
        deadline: Option<Instant>,
        samples: usize,
    ) -> (Card, usize) {
        let in_time = || deadline.is_none_or(|deadline| Instant::now() < deadline);
        let memory = CardMemory::new(view);
        let mut random = SplitMix64::new(self.seed ^ fingerprint(view));
        let prior = if self.inference {
            Prior::new(view)
        } else {
            Prior::neutral()
        };
        let mut totals = vec![0i64; legal.len()];
        let mut squares = vec![0i128; legal.len()];
        let mut kept = vec![0i64; legal.len()];
        let mut solved = 0;
        while solved < samples && in_time() {
            let Some(hands) = deal_with(view, &memory, &prior, &mut random) else {
                break;
            };
            let mut scores = vec![(0i64, 0i64); legal.len()];
            let mut complete = true;
            let mut index = 0;
            while index < legal.len() && complete {
                scores[index] = score(view, &hands, legal[index], solver);
                complete = in_time() || index == legal.len() - 1;
                index += 1;
            }
            if !complete {
                break;
            }
            for (((total, square), held), (score, own)) in totals
                .iter_mut()
                .zip(&mut squares)
                .zip(&mut kept)
                .zip(&scores)
            {
                *total = total.wrapping_add(*score);
                *square += i128::from(*score) * i128::from(*score);
                *held = held.wrapping_add(*own);
            }
            solved += 1;
        }
        if solved == 0 {
            return (self.rules.choose_card(view), 0);
        }
        (
            legal[best_index(&totals, &squares, &kept, solved, self.style.risk_weight())],
            solved,
        )
    }
}

/// The card with the best average score over the samples, plus the risk weight times the
/// standard deviation of its scores. Cards that score alike keep the most card points for the
/// bot's team (issue #695): a failed contract scores the same whatever the cards are worth, so
/// the points the team keeps decide. The first of the rest.
fn best_index(totals: &[i64], squares: &[i128], kept: &[i64], solved: usize, risk: f64) -> usize {
    let value = |index: usize| {
        let mean = totals[index] as f64 / solved as f64;
        let variance = squares[index] as f64 / solved as f64 - mean * mean;
        mean + risk * variance.max(0.0).sqrt()
    };
    let better = |index: usize, best: usize| {
        let (ahead, behind) = if risk == 0.0 {
            // The totals compare exactly.
            (totals[index], totals[best])
        } else {
            // The values are floats: the points break only a tie of values.
            let (a, b) = (value(index), value(best));
            if a != b {
                return a > b;
            }
            (0, 0)
        };
        if ahead != behind {
            ahead > behind
        } else {
            kept[index] > kept[best]
        }
    };
    (1..totals.len()).fold(
        0,
        |best, index| {
            if better(index, best) { index } else { best }
        },
    )
}

impl BotStrategy for SamplingStrategy {
    fn decide_auction(&self, view: &AuctionView) -> AuctionDecision {
        self.bid(view)
    }

    fn choose_card(&self, view: &PlayView) -> Card {
        let legal = &view.legal_cards;
        if legal.len() == 1
            || matches!(
                view.variant,
                Variant::Klaberjass | Variant::Schieber | Variant::Coiffeur | Variant::Differenzler
            )
            || view.tricks.len() + 1 < self.first_searched_trick
        {
            return self.rules.choose_card(view);
        }
        if let Some(ace) = sure_ace_lead(view) {
            return ace;
        }
        let legal: Vec<Card> = keeping_trumps_in_defence(view, legal)
            .into_iter()
            .filter(|&card| !gambles_a_ten(view, card))
            .collect();
        let started = Instant::now();
        let search = Search::begin();
        let samples = search.samples(self.samples, MIN_LOADED_SAMPLES);
        let deadline = self.budget.and_then(|budget| started.checked_add(budget));
        let pooled = SOLVERS.lock().unwrap_or_else(PoisonError::into_inner).pop();
        let mut solver = pooled.unwrap_or_default();
        let (card, used) = self.search(view, &legal, &mut solver, deadline, samples);
        SOLVERS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(solver);
        load::observe(&Decision {
            kind: DecisionKind::Card,
            elapsed: started.elapsed(),
            samples: used,
            full_samples: self.samples,
            searching: search.searching,
        });
        card
    }
}

/// The sure ace of a plain suit that the bot leads with, if it holds one: no opponent can beat it
/// nor trump it. Sampling scores the leads on average, and a sure ace can score below a lower card
/// in a few samples, so it is cashed before it can be lost to a discard (issue #696).
fn sure_ace_lead(view: &PlayView) -> Option<Card> {
    if !view.current_trick.is_empty() {
        return None;
    }
    let memory = CardMemory::new(view);
    view.legal_cards.iter().copied().find(|card| {
        card.rank == Rank::Ace
            && !view.trump.is_trump(card.suit)
            && holds(*card, card.suit, 3, view, &memory)
    })
}

/// Whether the card is a plain-suit ten that would take the lead from the opponents and may still
/// be beaten. Sampling can favour it on the deals where it wins, but it hands ten points to the
/// opponents when it does not, so the bot does not search it (issue #702).
fn gambles_a_ten(view: &PlayView, card: Card) -> bool {
    let trick: Vec<Card> = view
        .current_trick
        .iter()
        .map(|played| played.card)
        .collect();
    if trick.is_empty() || !plain_ten(card, view.trump) {
        return false;
    }
    let lead = trick[0].suit;
    let winner = view.current_trick[rules::winning_index(&trick, view.trump)];
    winner.seat % 2 != view.seat % 2
        && rules::beats(card, winner.card, lead, view.trump)
        && !holds(card, lead, 3 - trick.len(), view, &CardMemory::new(view))
}

/// Deals the unseen cards to the other three seats: each seat first receives the cards it revealed
/// with its announcements and still holds, then as many more cards as it still holds, and no card
/// of a suit it has shown to be void in. The most constrained cards are dealt first. Returns
/// `None` when no consistent deal is found.
#[cfg(test)]
pub(crate) fn deal(
    view: &PlayView,
    memory: &CardMemory,
    random: &mut SplitMix64,
) -> Option<[Vec<Card>; 4]> {
    deal_with(view, memory, &Prior::new(view), random)
}

/// The same, biased by the given prior.
fn deal_with(
    view: &PlayView,
    memory: &CardMemory,
    prior: &Prior,
    random: &mut SplitMix64,
) -> Option<[Vec<Card>; 4]> {
    let mut capacity = [8i32; 4];
    for played in view.tricks.iter().flatten().chain(&view.current_trick) {
        capacity[played.seat] -= 1;
    }
    capacity[view.seat] = 0;
    let known: [Vec<Card>; 4] = std::array::from_fn(|seat| memory.known_cards(seat));
    for seat in 0..4 {
        capacity[seat] -= known[seat].len() as i32;
    }
    let mut unseen = memory.unseen_cards();
    unseen.retain(|card| !known.iter().any(|cards| cards.contains(card)));
    (0..DEAL_ATTEMPTS)
        .find_map(|_| try_deal(view, memory, prior, &known, &unseen, capacity, random))
}

fn try_deal(
    view: &PlayView,
    memory: &CardMemory,
    prior: &Prior,
    known: &[Vec<Card>; 4],
    unseen: &[Card],
    mut capacity: [i32; 4],
    random: &mut SplitMix64,
) -> Option<[Vec<Card>; 4]> {
    let mut hands: [Vec<Card>; 4] = Default::default();
    hands[view.seat].extend_from_slice(&view.hand);
    for seat in 0..4 {
        hands[seat].extend_from_slice(&known[seat]);
    }
    let mut cards = unseen.to_vec();
    for index in (1..cards.len()).rev() {
        let other = random.next_int(index as i32 + 1) as usize;
        cards.swap(index, other);
    }
    // A stable sort.
    cards.sort_by_key(|&card| allowed_seats(card, view, memory));
    for card in cards {
        let share = |seat: Seat| capacity[seat] * prior.weight(seat, card) as i32;
        let total: i32 = (0..4)
            .filter(|&seat| allows(seat, card, view, memory))
            .map(share)
            .sum();
        if total == 0 {
            return None;
        }
        let mut pick = random.next_int(total);
        for seat in 0..4 {
            if !allows(seat, card, view, memory) {
                continue;
            }
            pick -= share(seat);
            if pick < 0 {
                hands[seat].push(card);
                capacity[seat] -= 1;
                break;
            }
        }
    }
    Some(hands)
}

fn allowed_seats(card: Card, view: &PlayView, memory: &CardMemory) -> usize {
    (0..4)
        .filter(|&seat| allows(seat, card, view, memory))
        .count()
}

fn allows(seat: Seat, card: Card, view: &PlayView, memory: &CardMemory) -> bool {
    seat != view.seat && !memory.shown_void(seat, card.suit)
}

/// The score difference the bot's team can force in the sample after playing the card, and the card
/// points the team keeps there (they break a tie between cards that score alike).
fn score(
    view: &PlayView,
    hands: &[Vec<Card>; 4],
    card: Card,
    solver: &mut DoubleDummySolver,
) -> (i64, i64) {
    let mut remaining = hands.clone();
    let own = &mut remaining[view.seat];
    if let Some(index) = own.iter().position(|&held| held == card) {
        own.remove(index);
    }
    let mut tricks = view.tricks.clone();
    let mut trick = view.current_trick.clone();
    trick.push(SeatCard {
        seat: view.seat,
        card,
    });
    if trick.len() == 4 {
        tricks.push(trick);
        trick = Vec::new();
    }
    let solution = solver.solve(&Position {
        hands: remaining,
        trump: view.trump,
        tricks,
        current_trick: trick,
        first_leader: view.seat,
        direction: view.direction,
    });
    let kept = if view.seat.is_multiple_of(2) {
        solution.north_south_points
    } else {
        solution.east_west_points
    };
    (
        outcome(
            view,
            hands,
            solution.north_south_points,
            solution.east_west_points,
        ),
        i64::from(kept),
    )
}

/// The bot's team's score less the opponents', as the engine scores the round with these points
/// (US-060): the solved points include the dix de der and the belote, and the announcements that
/// scored are added, and in Contrée the bid for the team that wins the contract (US-130). Neither the coinche, which doubles both scores, nor the capot, which the
/// solver does not count, changes the best card.
pub(crate) fn outcome(
    view: &PlayView,
    hands: &[Vec<Card>; 4],
    north_south: i32,
    east_west: i32,
) -> i64 {
    let belote = belote_points(view, hands);
    let mut announcements = [0i32; 2];
    for declaration in view
        .revealed_announcements
        .iter()
        .filter(|declaration| declaration.scored)
    {
        for announcement in &declaration.announcements {
            announcements[declaration.seat % 2] += announcement.value;
        }
    }
    // Four tricks each: the solver does not count tricks, so no capot.
    let result = scoring::score(
        &Totals {
            variant: view.variant,
            north_south_declares: view.declaring_seat.is_multiple_of(2),
            contract_value: if view.variant == Variant::Contree {
                view.contract_value
            } else {
                0
            },
            coinched: false,
            recontra: false,
            no_trumps: false,
            doublings: 0,
            north_south_jack_of_trumps: false,
            north_south_card_points: north_south - belote[0],
            east_west_card_points: east_west - belote[1],
            north_south_dix_de_der: 0,
            east_west_dix_de_der: 0,
            north_south_belote: belote[0],
            east_west_belote: belote[1],
            north_south_tricks: 4,
            north_south_announcements: announcements[0],
            east_west_announcements: announcements[1],
            capot_points: crate::scoring::default_capot_points(),
        },
        &[] as &[Declaration],
    );
    let difference = i64::from(result.north_south_awarded) - i64::from(result.east_west_awarded);
    if view.seat.is_multiple_of(2) {
        difference
    } else {
        -difference
    }
}

/// The belote points of each team in the sample: 20 for every seat dealt the king and queen of a
/// trump suit.
fn belote_points(view: &PlayView, hands: &[Vec<Card>; 4]) -> [i32; 2] {
    let mut points = [0; 2];
    for seat in 0..4 {
        let dealt: Vec<Card> = hands[seat]
            .iter()
            .copied()
            .chain(
                view.tricks
                    .iter()
                    .flatten()
                    .chain(&view.current_trick)
                    .filter(|played| played.seat == seat)
                    .map(|played| played.card),
            )
            .collect();
        for suit in Suit::ALL {
            if view.trump.is_trump(suit)
                && dealt.contains(&Card::new(Rank::King, suit))
                && dealt.contains(&Card::new(Rank::Queen, suit))
            {
                points[seat % 2] += 20;
            }
        }
    }
    points
}

/// A number identifying the bot's view that is the same in every run: it mixes the hash of each rank's
/// label, not an address or a randomly keyed hash.
fn fingerprint(view: &PlayView) -> i64 {
    let mut hash = 31i64
        .wrapping_mul(view.seat as i64)
        .wrapping_add(view.trump.ordinal() as i64);
    for &card in &view.hand {
        hash = mix(hash, card);
    }
    for played in view.tricks.iter().flatten().chain(&view.current_trick) {
        hash = mix(
            hash.wrapping_mul(7).wrapping_add(played.seat as i64),
            played.card,
        );
    }
    hash
}

/// The same for an auction view: the seat, the hand and the calls so far.
fn auction_fingerprint(view: &AuctionView) -> i64 {
    let mut hash = 31i64
        .wrapping_mul(view.seat as i64)
        .wrapping_add(view.auction.len() as i64);
    for &card in &view.hand {
        hash = mix(hash, card);
    }
    for call in &view.auction {
        hash = hash
            .wrapping_mul(7)
            .wrapping_add(call.seat as i64 * 1000 + i64::from(call.value));
    }
    hash
}

fn mix(hash: i64, card: Card) -> i64 {
    hash.wrapping_mul(GOLDEN_GAMMA)
        ^ 31i64
            .wrapping_mul(i64::from(card.rank.label_hash()))
            .wrapping_add(card.suit.ordinal() as i64)
}

#[cfg(test)]
mod tests {
    //! The tests that need the module's internals; the others are in `tests/sampling.rs`.

    use std::collections::HashSet;

    use super::*;
    use crate::announcements::{Announcement, AnnouncementKind};
    use crate::bidding::BiddingState;
    use crate::board::GameBoard;
    use crate::bot::turns::{play_turn, take_auction_turn};
    use crate::card::{Direction, Suit, Trump, Variant};
    use crate::rng::SplitMix64;

    fn card(code: &str) -> Card {
        code.parse().unwrap()
    }

    fn cards(codes: &str) -> Vec<Card> {
        codes.split_whitespace().map(card).collect()
    }

    /// A seeded Contrée deal played by rule-based bots up to the given number of tricks, or
    /// `None` if redealt.
    fn board_after_tricks(seed: i64, tricks: usize) -> Option<GameBoard> {
        let rules = RuleBasedStrategy::new();
        let mut bidding = BiddingState::new(Variant::Contree, 0, Box::new(SplitMix64::new(seed)));
        while bidding.completed_board().is_none() && bidding.deals() == 1 {
            take_auction_turn(&mut bidding, &rules).unwrap();
        }
        let mut board = bidding.into_board()?;
        while board.play_view(board.active_seat()).tricks.len() < tricks
            || board.reviewing_completed_trick()
        {
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
            } else {
                play_turn(&mut board, &rules).unwrap();
            }
        }
        Some(board)
    }

    /// The cards the seat has played so far.
    fn played(view: &PlayView, seat: Seat) -> usize {
        view.tricks
            .iter()
            .flatten()
            .chain(&view.current_trick)
            .filter(|played| played.seat == seat)
            .count()
    }

    #[test]
    fn samples_deal_the_unseen_cards_consistently_with_what_the_bot_saw() {
        for seed in 1..=20 {
            let Some(board) = board_after_tricks(seed, 4) else {
                continue;
            };
            let view = board.play_view(board.active_seat());
            let memory = CardMemory::new(&view);

            let hands = deal(&view, &memory, &mut SplitMix64::new(seed)).expect("a deal");

            assert_eq!(hands[view.seat], view.hand);
            let mut dealt = HashSet::new();
            for (seat, hand) in hands.iter().enumerate() {
                assert_eq!(
                    hand.len(),
                    8 - played(&view, seat),
                    "cards held at seat {seat}"
                );
                for &card in hand {
                    assert!(dealt.insert(card), "dealt once: {card:?}");
                    if seat != view.seat {
                        assert!(memory.unseen(card), "not seen yet: {card:?}");
                        assert!(
                            !memory.shown_void(seat, card.suit),
                            "no card of a suit seat {seat} lacks"
                        );
                    }
                }
            }
            for card in &view.hand {
                dealt.remove(card);
            }
            assert_eq!(
                dealt,
                memory.unseen_cards().into_iter().collect::<HashSet<_>>()
            );
        }
    }

    #[test]
    fn an_unrepresentably_long_budget_means_no_deadline() {
        let board = (1..=20)
            .find_map(|seed| board_after_tricks(seed, 3))
            .expect("a board");
        let view = board.play_view(board.active_seat());
        let strategy = SamplingStrategy::with_settings(1, 2, Some(Duration::MAX), 1);
        assert!(view.legal_cards.contains(&strategy.choose_card(&view)));
    }

    fn spade_tierce() -> Announcement {
        Announcement {
            kind: AnnouncementKind::Tierce,
            cards: cards("JS QS KS"),
            value: 20,
            suit: Some(Suit::Spades),
        }
    }

    fn declaration(seat: Seat, scored: bool, announcement: Announcement) -> Declaration {
        Declaration {
            seat,
            announcements: vec![announcement],
            scored,
        }
    }

    /// A completed trick led from the given seat, its cards in play order.
    fn seat_cards(leader: Seat, codes: &str) -> Vec<SeatCard> {
        cards(codes)
            .into_iter()
            .enumerate()
            .map(|(index, card)| SeatCard {
                seat: (leader + index) % 4,
                card,
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn view(
        seat: Seat,
        hand: Vec<Card>,
        variant: Variant,
        contract_value: i32,
        tricks: Vec<Vec<SeatCard>>,
        announcements: bool,
        revealed: Vec<Declaration>,
    ) -> PlayView {
        PlayView {
            seat,
            hand: hand.clone(),
            legal_cards: hand,
            trump: Trump::Hearts,
            variant,
            contract_value,
            coinched: false,
            declaring_seat: 0,
            tricks,
            current_trick: Vec::new(),
            announcements,
            revealed_announcements: revealed,
            players: 4,
            predictions: Vec::new(),
            direction: Direction::Clockwise,
            auction: Vec::new(),
        }
    }

    #[test]
    fn deals_revealed_cards_to_their_owners() {
        let tricks = vec![seat_cards(1, "JS 7S 8S 9S"), seat_cards(1, "7D 8D 9D 10D")];
        let view = view(
            0,
            cards("AC KC 10C AD AH KH"),
            Variant::Classic,
            0,
            tricks,
            true,
            vec![declaration(1, false, spade_tierce())],
        );
        let memory = CardMemory::new(&view);

        for sample in 0..200 {
            let hands = deal(&view, &memory, &mut SplitMix64::new(sample)).expect("a deal");
            assert!(
                hands[1].contains(&card("QS")) && hands[1].contains(&card("KS")),
                "{hands:?}"
            );
            assert!(hands.iter().all(|hand| hand.len() == 6), "{hands:?}");
        }
    }

    #[test]
    fn a_bid_moves_the_strong_trumps_to_the_bidder_without_making_any_hand_impossible() {
        use crate::bidding::{CallType, SeatCall};
        let tricks = vec![seat_cards(1, "7S 8S 9S 10S")];
        let mut with_bid = view(
            0,
            cards("AC KC 10C AD AH KH 7C"),
            Variant::Contree,
            80,
            tricks,
            false,
            Vec::new(),
        );
        with_bid.auction = vec![SeatCall {
            seat: 1,
            r#type: CallType::Bid,
            value: 100,
            trump: Some(Trump::Hearts),
        }];
        let mut without = with_bid.clone();
        without.auction = Vec::new();
        let jack = card("JH");
        let holders = |view: &PlayView| {
            let memory = CardMemory::new(view);
            let mut held = [0usize; 4];
            for sample in 0..2000 {
                let hands = deal(view, &memory, &mut SplitMix64::new(sample)).expect("a deal");
                for (seat, hand) in hands.iter().enumerate() {
                    held[seat] += usize::from(hand.contains(&jack));
                }
            }
            held
        };

        let plain = holders(&without);
        let biased = holders(&with_bid);

        assert!(biased[1] > plain[1] + 300, "{plain:?} {biased:?}");
        assert!(biased[2] > 0 && biased[3] > 0, "{biased:?}");
        assert_eq!(biased.iter().sum::<usize>(), 2000 - biased[0]);
    }

    const NO_HANDS: [Vec<Card>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];

    #[test]
    fn scores_a_failed_contract_as_the_defenders_winning_everything() {
        let view = view(
            1,
            Vec::new(),
            Variant::Contree,
            100,
            Vec::new(),
            false,
            Vec::new(),
        );

        assert_eq!(
            outcome(&view, &NO_HANDS, 90, 72),
            162 + 100,
            "the declarers made 90 of their 100, so the defenders win 162 and the bid"
        );
        assert_eq!(
            outcome(&view, &NO_HANDS, 110, 52),
            52 - 110 - 100,
            "the declarers made their contract and score the bid"
        );
    }

    /// North (seat 0) took the contract and is the bot.
    fn north_view(variant: Variant, contract: i32, revealed: Vec<Declaration>) -> PlayView {
        view(0, Vec::new(), variant, contract, Vec::new(), true, revealed)
    }

    #[test]
    fn outcome_matches_round_scoring() {
        let north_belote = [cards("KH QH"), Vec::new(), Vec::new(), Vec::new()];
        let classic = north_view(Variant::Classic, 0, Vec::new());

        assert_eq!(outcome(&classic, &NO_HANDS, 82, 80), 2, "made");
        assert_eq!(outcome(&classic, &NO_HANDS, 81, 81), -162, "a tie fails");
        assert_eq!(
            outcome(&classic, &north_belote, 92, 70),
            22,
            "made thanks to the Belote"
        );
        let contree = north_view(
            Variant::Contree,
            100,
            vec![declaration(0, true, spade_tierce())],
        );
        assert_eq!(
            outcome(&contree, &NO_HANDS, 90, 72),
            110 + 100 - 72,
            "made thanks to the tierce, the bid counted for the taker"
        );
    }

    #[test]
    fn unscored_declarations_add_nothing() {
        let view = north_view(
            Variant::Classic,
            0,
            vec![declaration(0, false, spade_tierce())],
        );

        assert_eq!(outcome(&view, &NO_HANDS, 81, 81), -162);
    }

    /// The ranking of two cards from their scores over the samples.
    fn ranked(first: [i64; 2], second: [i64; 2], risk: f64) -> usize {
        let totals = [first, second].map(|samples| samples.iter().sum());
        let squares = [first, second]
            .map(|samples| samples.iter().map(|&score| i128::from(score * score)).sum());
        best_index(&totals, &squares, &[0, 0], 2, risk)
    }

    #[test]
    fn risk_ranks_by_mean_and_spread() {
        assert_eq!(ranked([10, 10], [-5, 25], -0.15), 0, "the steadier card");
        assert_eq!(ranked([10, 10], [-5, 25], 0.15), 1, "the swingier card");
        assert_eq!(ranked([10, 10], [-5, 25], 0.0), 0, "the first of equals");
    }

    #[test]
    fn a_tie_keeps_the_card_that_keeps_the_points() {
        // Issue #695: a lost contract scores alike for every card, so the points the team keeps decide.
        for risk in [0.0, -0.15, 0.15] {
            assert_eq!(
                best_index(&[-252, -252], &[0, 0], &[49, 60], 1, risk),
                1,
                "the card that keeps the ace's points, at risk {risk}"
            );
        }
        assert_eq!(
            best_index(&[-252, -250], &[0, 0], &[49, 60], 1, 0.0),
            1,
            "a better score still wins"
        );
    }

    #[test]
    fn one_sample_has_no_spread() {
        for risk in [-0.15, 0.15] {
            assert_eq!(best_index(&[10, 20], &[100, 400], &[0, 0], 1, risk), 1);
        }
    }

    // The learned bidding (US-241).

    fn bidding_view(hand: &str) -> AuctionView {
        let bidding = BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(1)));
        let mut view = bidding.auction_view(bidding.active_seat());
        view.hand = hand
            .split_whitespace()
            .map(|code| code.parse().unwrap())
            .collect();
        view
    }

    #[test]
    fn with_too_few_samples_the_learned_model_bids_alone() {
        // Every bid is worth more than passing, the higher the better; the rules pass this hand.
        let model = crate::bot::bid_model::test_linear(&[(35, 100.0)], 0.0);
        let view = bidding_view("7C 8C 7D 8D 7H 8H 7S 8S");
        let strategy =
            SamplingStrategy::with_settings(1, 50, Some(Duration::ZERO), 3).with_bid_model(model);
        assert_eq!(
            SamplingStrategy::with_settings(1, 50, Some(Duration::ZERO), 3).decide_auction(&view),
            AuctionDecision::Pass
        );
        assert_eq!(
            strategy.decide_auction(&view),
            AuctionDecision::Bid {
                value: 160,
                trump: Trump::Clubs
            }
        );
    }

    #[test]
    fn the_model_can_veto_a_bid_the_rollouts_like() {
        let view = bidding_view("JS 9S AS 10S KS QS JH 9H");
        let plain = SamplingStrategy::with_settings(1, 50, None, 3).with_bid_samples(40);
        assert!(matches!(
            plain.decide_auction(&view),
            AuctionDecision::Bid { .. }
        ));
        let veto = crate::bot::bid_model::test_linear(&[(35, -1000.0)], 0.0);
        assert_eq!(
            plain.with_bid_model(veto).decide_auction(&view),
            AuctionDecision::Pass
        );
    }

    #[test]
    fn the_same_view_gets_the_same_call_with_the_model() {
        let model = crate::bot::bid_model::test_linear(
            &(0..8).map(|input| (input, 10.0)).collect::<Vec<_>>(),
            0.0,
        );
        let view = bidding_view("JS 9S AS 10S KS 7H 8D 8C");
        let call = || {
            SamplingStrategy::with_settings(1, 50, None, 3)
                .with_bid_samples(40)
                .with_bid_model(model)
                .decide_auction(&view)
        };
        assert_eq!(call(), call());
    }

    #[test]
    fn a_style_moves_the_rollout_bid() {
        let bids = |style| {
            let strategy = SamplingStrategy::with_settings(1, 50, None, 3)
                .with_bid_samples(60)
                .with_style(style);
            (0..40)
                .filter(|&seed| {
                    let bidding =
                        BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(seed)));
                    let view = bidding.auction_view(bidding.active_seat());
                    matches!(strategy.decide_auction(&view), AuctionDecision::Bid { .. })
                })
                .count()
        };
        let cautious = bids(Style::Cautious);
        let balanced = bids(Style::Balanced);
        let aggressive = bids(Style::Aggressive);

        assert!(
            cautious < balanced && balanced < aggressive,
            "{cautious} {balanced} {aggressive}"
        );
    }

    #[test]
    fn the_aggressive_search_bot_coinches_less_boldly_than_the_rules() {
        let search = |style| {
            SamplingStrategy::new(1)
                .with_style(style)
                .rules
                .coinche_margin()
        };

        for style in [Style::Cautious, Style::Balanced] {
            assert_eq!(search(style), style.coinche_margin());
        }
        assert!(search(Style::Aggressive) > Style::Aggressive.coinche_margin());
        assert!(search(Style::Aggressive) < Style::Balanced.coinche_margin());
    }

    #[test]
    fn styled_bots_only_make_legal_calls() {
        for variant in [Variant::Contree, Variant::Classic] {
            for deal in 0..100 {
                let bots =
                    Style::of_seats(deal).map(|style| RuleBasedStrategy::new().with_style(style));
                let mut bidding = BiddingState::new(variant, 0, Box::new(SplitMix64::new(deal)));
                while bidding.completed_board().is_none() && bidding.deals() == 1 {
                    let bot = &bots[bidding.active_seat()];
                    take_auction_turn(&mut bidding, bot).unwrap();
                }
            }
        }
    }

    #[test]
    fn the_fingerprint_mixes_the_label_hash_of_the_ranks() {
        // 31 × seat + trump, then (hash × golden gamma) ^ (31 × the hash of "A" + clubs).
        let view = view(
            1,
            cards("AC"),
            Variant::Classic,
            0,
            Vec::new(),
            false,
            Vec::new(),
        );
        let start: i64 = 31 + 2;

        assert_eq!(
            fingerprint(&view),
            start.wrapping_mul(0x9E3779B97F4A7C15_u64 as i64) ^ (31 * 65)
        );
    }

    /// Issue #695: at trick 6 the Challenging bot (seat 2) is void in clubs and trumps, holds ♠A ♠7 ♦8, and its
    /// opponents win the trick. Discarding the ♠A gives them 11 points and loses the ace that wins the last spade trick.
    #[test]
    fn a_bot_does_not_discard_its_ace_onto_a_trick_its_opponents_win() {
        let seed: i64 = -8957457535913285579;
        let mut bidding = BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(seed)));
        bidding.pass(0).unwrap();
        bidding.bid(1, 80, Trump::Spades).unwrap();
        bidding.bid(2, 90, Trump::Hearts).unwrap();
        bidding.coinche(3).unwrap();
        while bidding.completed_board().is_none() {
            let seat = bidding.active_seat();
            bidding.pass(seat).unwrap();
        }
        let mut board = bidding.into_board().unwrap();

        let tricks = [
            [(0, "7C"), (1, "AC"), (2, "KC"), (3, "9C")],
            [(1, "8C"), (2, "8H"), (3, "QC"), (0, "JC")],
            [(2, "7D"), (3, "AD"), (0, "9D"), (1, "KD")],
            [(3, "10H"), (0, "9S"), (1, "7H"), (2, "JH")],
            [(2, "QH"), (3, "9H"), (0, "JD"), (1, "KH")],
        ];
        for trick in tricks {
            for (seat, code) in trick {
                board.play(seat, card(code), false).unwrap();
            }
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
            }
        }
        // Trick 6: its opponents' cards, then the bot's own turn.
        for (seat, code) in [(3, "10C"), (0, "QD"), (1, "JS")] {
            board.play(seat, card(code), false).unwrap();
        }
        let view = board.play_view(2);
        let mut held = view.hand.clone();
        held.sort_by_key(|card| card.to_string());
        let mut expected = cards("AS 7S 8D");
        expected.sort_by_key(|card| card.to_string());
        assert_eq!(held, expected, "the bot's last three cards");

        let bot = SamplingStrategy::with_settings(seed, 50, None, 1);
        let choice = bot.choose_card(&view);
        assert_ne!(
            choice,
            card("AS"),
            "the bot gave its sure ace to the opponents"
        );
    }

    /// Issue #696: at trick 3 the Challenging declarer (seat 2) leads with ♥J Q, ♠A 7, ♦8 7, and its
    /// opponents hold ♠K and ♠J 10 8, so its ♠A is a sure winner. It must not lead the ♦7 into the
    /// opponents' ♦A and ♦K.
    #[test]
    fn a_declarer_cashes_its_sure_ace_on_lead() {
        let seed: i64 = -8957457535913285579;
        let mut bidding = BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(seed)));
        bidding.pass(0).unwrap();
        bidding.bid(1, 80, Trump::Spades).unwrap();
        bidding.bid(2, 90, Trump::Hearts).unwrap();
        bidding.coinche(3).unwrap();
        while bidding.completed_board().is_none() {
            let seat = bidding.active_seat();
            bidding.pass(seat).unwrap();
        }
        let mut board = bidding.into_board().unwrap();

        let tricks = [
            [(0, "7C"), (1, "AC"), (2, "KC"), (3, "9C")],
            [(1, "8C"), (2, "8H"), (3, "QC"), (0, "JC")],
        ];
        for trick in tricks {
            for (seat, code) in trick {
                board.play(seat, card(code), false).unwrap();
            }
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
            }
        }
        let view = board.play_view(2);
        let mut held = view.hand.clone();
        held.sort_by_key(|card| card.to_string());
        let mut expected = cards("JH QH AS 7S 8D 7D");
        expected.sort_by_key(|card| card.to_string());
        assert_eq!(held, expected, "the bot's cards on trick 3");

        for bot_seed in 0..12_i64 {
            let bot = SamplingStrategy::with_settings(bot_seed * 7919 + 3, 50, None, 1);
            assert_eq!(
                bot.choose_card(&view),
                card("AS"),
                "the declarer leads its sure ace whatever the sample"
            );
        }
    }
}
