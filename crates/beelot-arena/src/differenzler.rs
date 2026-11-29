//! The arena for Differenzler (US-222), where everyone plays for themselves: the first bot takes one seat, the second
//! bot the others, and the report compares the penalties they pay per deal. Every deal is played once with the first bot
//! in each seat.

use beelot_game::SplitMix64;
use beelot_game::bidding::BiddingState;
use beelot_game::bot::arena::ArenaBot;
use beelot_game::scoring::RoundSummary;

use crate::report_format::fixed;

/// The mean penalty per deal of each bot's seats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Penalties {
    pub first: f64,
    pub second: f64,
}

/// Plays `deals` seeded deals at a table of `players`, each with the first bot in every seat in turn.
pub fn penalties(
    first: &dyn ArenaBot,
    second: &dyn ArenaBot,
    players: usize,
    deals: usize,
    seed: i64,
) -> Penalties {
    let mut totals = [0u64; 2];
    for deal in 0..deals {
        for tried in 0..players {
            let deal_seed = seed.wrapping_add(deal as i64);
            let summary = play(first, second, tried, players, deal % players, deal_seed);
            let record = summary.differenzler.expect("a Differenzler deal");
            for seat in 0..players {
                totals[usize::from(seat != tried)] += u64::from(record.penalty(seat));
            }
        }
    }
    let played = (deals * players) as f64;
    Penalties {
        first: totals[0] as f64 / played,
        second: totals[1] as f64 / (played * (players - 1) as f64),
    }
}

fn play(
    first: &dyn ArenaBot,
    second: &dyn ArenaBot,
    tried: usize,
    players: usize,
    dealer: usize,
    seed: i64,
) -> RoundSummary {
    let bot = |seat: usize| if seat == tried { first } else { second };
    let mut rng = SplitMix64::new(seed ^ 0x5eed);
    let mut bidding =
        BiddingState::differenzler(dealer, Box::new(SplitMix64::new(seed)), None, players);
    while bidding.completed_board().is_none() {
        let seat = bidding.active_seat();
        let decision = bot(seat).decide_auction(&bidding.auction_view(seat), &mut rng);
        bidding
            .apply(seat, decision)
            .expect("a bot's prediction is legal");
    }
    let mut board = bidding.into_board().expect("every seat predicted");
    while board.round_result().is_none() {
        if board.reviewing_completed_trick() {
            board
                .continue_after_trick()
                .expect("a trick is on the table");
            continue;
        }
        let seat = board.active_seat();
        let card = bot(seat).choose_card(&board.play_view(seat), &mut rng);
        board.play(seat, card, true).expect("a bot's card is legal");
    }
    board.round_summary().expect("the round is over")
}

/// The report as printed, ending with a newline.
pub fn report(
    first: &dyn ArenaBot,
    second: &dyn ArenaBot,
    players: usize,
    deals: usize,
    seed: i64,
) -> String {
    let found = penalties(first, second, players, deals, seed);
    format!(
        "Bot arena — Differenzler, {players} players\n\
         {} in one seat vs {} in the others, {deals} deals played from every seat, seed {seed}\n\
         \n\
         Mean penalty per deal: {} {}; {} {}\n",
        first.name(),
        second.name(),
        first.name(),
        fixed(found.first, 1, false),
        second.name(),
        fixed(found.second, 1, false),
    )
}

#[cfg(test)]
mod tests {
    use beelot_game::bot::arena::arena_bot;

    use super::*;

    #[test]
    fn the_current_bot_pays_less_than_the_random_one_and_runs_repeat() {
        let current = arena_bot("current").unwrap();
        let random = arena_bot("random").unwrap();
        for players in [3, 4] {
            let found = penalties(&*current, &*random, players, 60, 1);
            assert!(found.first < found.second, "{players}: {found:?}");
            assert_eq!(found, penalties(&*current, &*random, players, 60, 1));
        }
        let report = report(&*current, &*random, 3, 4, 1);
        assert!(report.starts_with("Bot arena — Differenzler, 3 players\n"));
        assert!(report.contains("Mean penalty per deal: current "));
    }
}
