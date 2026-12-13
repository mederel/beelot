//! The Challenging bot's Contrée bidding (US-237). Instead of a fixed threshold per hand, the bot
//! deals the cards it cannot see at random to the other three seats, plays each sampled deal out
//! with the rule-based bots for every contract it could bid, and bids the contract with the best
//! average score, if that beats what it expects from letting the auction go (the current
//! contract played against it, or a redeal). The same samples score every contract, so the
//! contracts are compared on the same deals. The coinche and the support of the partner's bid
//! stay with the rule-based bot.

use std::time::Instant;

use super::bid_model::BidModel;
use super::rule_based::RuleBasedStrategy;
use super::turns::play_turn;
use crate::bidding::AuctionView;
use crate::board::GameBoard;
use crate::card::{Card, Rank, Seat, Suit, Team, Trump};
use crate::rng::{SplitMix64, shuffle};
use crate::scoring::{self, Declaration, RoundResult, Totals};

const MIN_BID: i32 = 80;
const MAX_BID: i32 = 160;
/// How many points a bid must beat letting the auction go by, to cover what the samples cannot
/// show: the coinche, and the opponents' bids after it (fitted in the arena).
pub(crate) const BID_MARGIN: f64 = 12.0;
/// Fewer samples than this are too few to compare contracts: the bot bids by the rules.
pub(crate) const MIN_SAMPLES: usize = 24;

/// How many contracts the learned evaluation passes on to the rollouts (US-241); fitted in the arena.
pub(crate) const MODEL_KEEP: usize = 3;
/// The weight of the rollouts' mean in the blend with the learned evaluation, the model having
/// the rest; fitted in the arena.
pub(crate) const MODEL_WEIGHT: f64 = 0.25;

/// The `keep` contracts the model values most (the best level of each), in the order of `contracts`
/// among equals.
pub(crate) fn kept_contracts(
    model: &BidModel,
    view: &AuctionView,
    contracts: &[Trump],
    keep: usize,
) -> Vec<Trump> {
    let first_level = MIN_BID.max(view.highest_bid + 10);
    let mut ranked: Vec<(f64, usize)> = contracts
        .iter()
        .enumerate()
        .map(|(index, &trump)| {
            let best = (first_level..=MAX_BID)
                .step_by(10)
                .map(|level| model.value(view, trump, level))
                .fold(f64::NEG_INFINITY, f64::max);
            (best, index)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    ranked.truncate(keep);
    ranked.sort_by_key(|&(_, index)| index);
    ranked
        .into_iter()
        .map(|(_, index)| contracts[index])
        .collect()
}

/// The contract the rollouts favour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub value: i32,
    pub trump: Trump,
}

/// `margin` is how much the bid must beat letting the auction go by: [`BID_MARGIN`] for a
/// balanced bot, another value for another style (US-239).
///
/// With a `model` (US-241) only the [`MODEL_KEEP`] contracts it values most are rolled out, and
/// each bid and passing are valued at [`MODEL_WEIGHT`] of the rollouts' mean and the rest of the
/// model's value.
///
/// With the number of samples it used: `Some(Some(bid))` for the best bid, `Some(None)` when passing (or coinching) is expected to
/// score at least as well, and `None` when the budget allowed fewer than [`MIN_SAMPLES`] samples.
pub(crate) fn best_bid_counted(
    view: &AuctionView,
    players: &RuleBasedStrategy,
    samples: usize,
    deadline: Option<Instant>,
    random: &mut SplitMix64,
    margin: f64,
    model: Option<&BidModel>,
) -> (Option<Option<Choice>>, usize) {
    let first_level = MIN_BID.max(view.highest_bid + 10);
    if first_level > MAX_BID {
        return (Some(None), 0);
    }
    let levels: Vec<i32> = (first_level..=MAX_BID).step_by(10).collect();
    let mut contracts: Vec<Trump> = Trump::ALL
        .into_iter()
        .filter(|trump| trump.suit_contract() || view.all_trumps)
        .collect();
    if let Some(model) = model {
        contracts = kept_contracts(model, view, &contracts, MODEL_KEEP);
    }
    let team = Team::of(view.seat);
    // Per contract and level: the sum of the scores of the samples.
    let mut totals = vec![vec![0i64; levels.len()]; contracts.len()];
    let mut passing_total = 0i64;
    let mut done = 0;
    while done < samples && deadline.is_none_or(|deadline| Instant::now() < deadline) {
        let hands = deal(view, random);
        for (index, &trump) in contracts.iter().enumerate() {
            let result = play_out(&hands, trump, view.seat, view.dealer_index, view, players);
            for (total, &level) in totals[index].iter_mut().zip(&levels) {
                *total += score_for(&result, view.seat, level, trump, team);
            }
        }
        if let (Some(bidder), Some(trump)) = (view.highest_bidder_seat, view.highest_bid_suit) {
            let result = play_out(&hands, trump, bidder, view.dealer_index, view, players);
            passing_total += score_for(&result, bidder, view.highest_bid, trump, team);
        }
        done += 1;
    }
    if done < MIN_SAMPLES {
        return (None, done);
    }
    let mut best: Option<(f64, Choice)> = None;
    for (index, &trump) in contracts.iter().enumerate() {
        for (&level, &total) in levels.iter().zip(&totals[index]) {
            let mut mean = total as f64 / done as f64;
            if let Some(model) = model {
                mean = blend(mean, model.value(view, trump, level));
            }
            if best.is_none_or(|(best_mean, _)| mean > best_mean) {
                best = Some((
                    mean,
                    Choice {
                        value: level,
                        trump,
                    },
                ));
            }
        }
    }
    let mut passing = passing_total as f64 / done as f64;
    if let Some(model) = model {
        passing = blend(passing, model.pass_value(view));
    }
    (
        Some(
            best.filter(|(mean, _)| *mean > passing + margin)
                .map(|(_, choice)| choice),
        ),
        done,
    )
}

/// The rollouts' mean joined with the learned evaluation's value.
fn blend(rollouts: f64, model: f64) -> f64 {
    MODEL_WEIGHT * rollouts + (1.0 - MODEL_WEIGHT) * model
}

/// The unseen cards dealt at random to the other seats, eight each.
fn deal(view: &AuctionView, random: &mut SplitMix64) -> [Vec<Card>; 4] {
    let mut unseen: Vec<Card> = Suit::ALL
        .into_iter()
        .flat_map(|suit| Rank::ALL.into_iter().map(move |rank| Card::new(rank, suit)))
        .filter(|card| !view.hand.contains(card))
        .collect();
    shuffle(&mut unseen, random);
    let mut others = unseen.chunks(8);
    std::array::from_fn(|seat| {
        if seat == view.seat {
            view.hand.clone()
        } else {
            others.next().expect("24 unseen cards").to_vec()
        }
    })
}

/// Plays the round out with the given seat declaring, every seat playing by the rules.
pub fn play_out(
    hands: &[Vec<Card>; 4],
    trump: Trump,
    declarer: Seat,
    dealer: Seat,
    view: &AuctionView,
    players: &RuleBasedStrategy,
) -> RoundResult {
    let mut board = GameBoard::from_contract(
        hands.clone(),
        trump,
        declarer,
        MIN_BID,
        false,
        dealer,
        view.announcements,
    );
    loop {
        if let Some(result) = board.round_result() {
            return result.clone();
        }
        if board.reviewing_completed_trick() {
            board
                .continue_after_trick()
                .expect("a completed trick is under review");
        } else {
            play_turn(&mut board, players).expect("a rule-based bot plays a legal card");
        }
    }
}

/// The score difference of the bot's team, if the round's card points were scored under a contract
/// of the given value.
pub fn score_for(
    result: &RoundResult,
    declarer: Seat,
    value: i32,
    trump: Trump,
    team: Team,
) -> i64 {
    let north_south_declares = declarer.is_multiple_of(2);
    let tricks = match result.capot_team {
        Some(Team::NorthSouth) => 8,
        Some(Team::EastWest) => 0,
        None => 4,
    };
    let scored = scoring::score(
        &Totals {
            variant: crate::card::Variant::Contree,
            north_south_declares,
            contract_value: value,
            coinched: false,
            recontra: false,
            no_trumps: trump == Trump::NoTrumps,
            doublings: 0,
            north_south_jack_of_trumps: false,
            north_south_card_points: result.north_south_card_points,
            east_west_card_points: result.east_west_card_points,
            north_south_dix_de_der: result.north_south_dix_de_der,
            east_west_dix_de_der: result.east_west_dix_de_der,
            north_south_belote: result.north_south_belote_bonus,
            east_west_belote: result.east_west_belote_bonus,
            north_south_tricks: tricks,
            north_south_announcements: result.north_south_announcements,
            east_west_announcements: result.east_west_announcements,
            capot_points: scoring::default_capot_points(),
        },
        &[] as &[Declaration],
    );
    let difference = i64::from(scored.north_south_awarded) - i64::from(scored.east_west_awarded);
    if team == Team::NorthSouth {
        difference
    } else {
        -difference
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bidding::BiddingState;
    use crate::bot::bid_model::test_linear;
    use crate::card::Variant;

    #[test]
    fn the_model_ranking_keeps_only_the_best_contracts() {
        let model = test_linear(&(0..8).map(|input| (input, 10.0)).collect::<Vec<_>>(), 0.0);
        let bidding = BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(1)));
        let mut view = bidding.auction_view(bidding.active_seat());
        view.hand = "JS 9S AS 10S KS 7H 8H 8D"
            .split_whitespace()
            .map(|code| code.parse().unwrap())
            .collect();
        // Five spades are worth 50, two hearts 20, one diamond 10, no clubs 0.
        let kept = kept_contracts(model, &view, &Trump::ALL, 2);
        assert_eq!(kept, vec![Trump::Hearts, Trump::Spades]);
    }
}
