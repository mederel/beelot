//! Self-play data for the learned bid evaluation (US-241). Seeded Contrée auctions are played by a
//! rotation of arena bots; at every bidding turn that is not the support of the partner's contract,
//! one row records the seat's view and what each bid and passing is worth: the true deal played out
//! with the rule-based bots for every trump, scored at every level, as the Challenging bot's
//! rollouts do for the deals it samples (`bot::bid_rollout`). The rows are JSON lines, documented
//! in `pages/docs/arena.html`.

use std::io::{self, Write};

use beelot_game::bidding::{AuctionView, BiddingState};
use beelot_game::bot::arena::{ArenaBot, arena_bot};
use beelot_game::bot::bid_rollout::{play_out, score_for};
use beelot_game::bot::rule_based::RuleBasedStrategy;
use beelot_game::{Card, ClassicRules, SplitMix64, Team, Trump, Variant};
use serde::{Deserialize, Serialize};

const MIN_BID: i32 = 80;
const MAX_BID: i32 = 160;

/// What bidding `first_level`, `first_level + 10`, … in `trump` is worth to the seat's team, in
/// score points.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrumpScores {
    pub trump: Trump,
    pub first_level: i32,
    pub scores: Vec<i32>,
}

/// One bidding turn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BidRow {
    /// The seed the deal was dealt from.
    pub seed: i64,
    pub view: AuctionView,
    pub bids: Vec<TrumpScores>,
    /// What letting the auction go is worth: the current contract played against the team, or 0.
    pub pass: i32,
}

/// The rows of one seeded deal; seat `s` is played by `bots[(rotation + s) % bots.len()]`.
pub fn rows_for_deal(
    seed: i64,
    dealer: usize,
    bots: &[Box<dyn ArenaBot>],
    rotation: usize,
) -> Vec<BidRow> {
    let mut bidding = BiddingState::dealt_from_with_rules(
        Variant::Contree,
        dealer,
        Box::new(SplitMix64::new(seed)),
        None,
        ClassicRules::classic(),
    )
    .with_announcements(true)
    .with_all_trumps(true);
    let hands: [Vec<Card>; 4] = std::array::from_fn(|seat| bidding.hand(seat).to_vec());
    let players = RuleBasedStrategy::new();
    let mut bot_random = SplitMix64::new(seed);
    let mut rows = Vec::new();
    while bidding.completed_board().is_none() && bidding.deals() == 1 {
        let seat = bidding.active_seat();
        let view = bidding.auction_view(seat);
        if !view.partner_holds_contract() && view.highest_bid + 10 <= MAX_BID {
            rows.push(label(seed, view.clone(), &hands, &players));
        }
        let bot = &bots[(rotation + seat) % bots.len()];
        let decision = bot.decide_auction(&view, &mut bot_random);
        bidding
            .apply(seat, decision)
            .expect("an arena bot makes a legal call");
    }
    rows
}

/// Plays the true deal out for every bid the seat could make and for letting the auction go.
fn label(
    seed: i64,
    view: AuctionView,
    hands: &[Vec<Card>; 4],
    players: &RuleBasedStrategy,
) -> BidRow {
    let first_level = MIN_BID.max(view.highest_bid + 10);
    let team = Team::of(view.seat);
    let bids = Trump::ALL
        .into_iter()
        .map(|trump| {
            let result = play_out(hands, trump, view.seat, view.dealer_index, &view, players);
            let scores = (first_level..=MAX_BID)
                .step_by(10)
                .map(|level| score_for(&result, view.seat, level, trump, team) as i32)
                .collect();
            TrumpScores {
                trump,
                first_level,
                scores,
            }
        })
        .collect();
    let pass = match (view.highest_bidder_seat, view.highest_bid_suit) {
        (Some(bidder), Some(trump)) => {
            let result = play_out(hands, trump, bidder, view.dealer_index, &view, players);
            score_for(&result, bidder, view.highest_bid, trump, team) as i32
        }
        _ => 0,
    };
    BidRow {
        seed,
        view,
        bids,
        pass,
    }
}

/// Writes the rows of `deals` seeded deals, dealt from `seed_from`, one JSON line each, with the
/// named arena bots in rotation. Returns the number of rows.
pub fn export(
    seed_from: i64,
    deals: u32,
    bot_names: &[&str],
    out: &mut impl Write,
) -> io::Result<u64> {
    let bots: Vec<Box<dyn ArenaBot>> = bot_names
        .iter()
        .map(|name| arena_bot(name).map_err(|error| io::Error::other(error.to_string())))
        .collect::<io::Result<_>>()?;
    if bots.is_empty() {
        return Err(io::Error::other("The export needs at least one bot."));
    }
    let mut deal_seeds = SplitMix64::new(seed_from);
    let mut written = 0;
    for deal in 0..deals as usize {
        let seed = deal_seeds.next_long();
        for row in rows_for_deal(seed, deal % 4, &bots, deal) {
            serde_json::to_writer(&mut *out, &row)?;
            out.write_all(b"\n")?;
            written += 1;
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bots() -> Vec<Box<dyn ArenaBot>> {
        ["current", "cautious", "aggressive"]
            .into_iter()
            .map(|name| arena_bot(name).unwrap())
            .collect()
    }

    fn dealt(seed: i64, dealer: usize) -> BiddingState {
        BiddingState::dealt_from_with_rules(
            Variant::Contree,
            dealer,
            Box::new(SplitMix64::new(seed)),
            None,
            ClassicRules::classic(),
        )
        .with_announcements(true)
        .with_all_trumps(true)
    }

    #[test]
    fn export_is_repeatable_for_a_seed() {
        let run = || {
            let mut out = Vec::new();
            export(7, 5, &["current", "cautious"], &mut out).unwrap();
            out
        };
        let first = run();
        assert!(!first.is_empty());
        assert_eq!(first, run());
    }

    #[test]
    fn row_has_a_label_per_legal_bid() {
        let rows = rows_for_deal(11, 0, &bots(), 0);
        assert!(!rows.is_empty());
        for row in &rows {
            let first = 80.max(row.view.highest_bid + 10);
            let trumps: Vec<Trump> = row.bids.iter().map(|bid| bid.trump).collect();
            assert_eq!(trumps, Trump::ALL, "all trumps and no trumps are on");
            for bid in &row.bids {
                assert_eq!(bid.first_level, first);
                assert_eq!(bid.scores.len() as i32, (160 - first) / 10 + 1);
            }
        }
    }

    #[test]
    fn pass_label_is_zero_when_nobody_bid() {
        let rows = rows_for_deal(11, 0, &bots(), 0);
        let first = &rows[0];
        assert_eq!(first.view.highest_bid, 0);
        assert_eq!(first.pass, 0);
    }

    #[test]
    fn label_equals_a_direct_play_out() {
        let seed = 21;
        let rows = rows_for_deal(seed, 1, &bots(), 0);
        let row = &rows[0];
        let bidding = dealt(seed, 1);
        let hands = std::array::from_fn(|seat| bidding.hand(seat).to_vec());
        let players = RuleBasedStrategy::new();
        let spades = row
            .bids
            .iter()
            .find(|bid| bid.trump == Trump::Spades)
            .unwrap();
        let result = play_out(&hands, Trump::Spades, row.view.seat, 1, &row.view, &players);
        let team = Team::of(row.view.seat);
        let expected = score_for(
            &result,
            row.view.seat,
            spades.first_level,
            Trump::Spades,
            team,
        );
        assert_eq!(i64::from(spades.scores[0]), expected);
    }
}
