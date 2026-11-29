//! Differenzler (US-222), the individual Jass: each player predicts the card points they will take and pays the
//! difference. This module holds a deal's record and the players' places; there is no team.

use serde::{Deserialize, Serialize};

use crate::card::Seat;

/// A match is twelve deals, so that three or four players deal equally often.
pub const DEALS: usize = 12;
/// The most a player may predict: every card point and the last trick.
pub const MAX_PREDICTION: u16 = 157;

/// A deal as it is scored: each seat's prediction and the card points it took.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DifferenzlerRound {
    pub dealer: Seat,
    /// By seat.
    pub predictions: Vec<u16>,
    /// By seat, the last trick's 5 included.
    pub points: Vec<u16>,
}

impl DifferenzlerRound {
    /// What the seat pays for the deal: the difference between its prediction and its points.
    pub fn penalty(&self, seat: Seat) -> u32 {
        u32::from(self.predictions[seat].abs_diff(self.points[seat]))
    }
}

/// A seat's place in a match: the penalties it paid and its rank, 1 being the best. No two seats share a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub seat: Seat,
    pub total: u32,
    pub place: u32,
}

/// The seats in place order: the lowest total first, a tie going to the lower penalty on the last deal, then to the
/// seat that comes first after the last dealer.
pub fn standings(rounds: &[&DifferenzlerRound], players: usize) -> Vec<Standing> {
    let last = rounds.last();
    let mut ranked: Vec<(u32, u32, usize, Seat)> = (0..players)
        .map(|seat| {
            (
                rounds.iter().map(|round| round.penalty(seat)).sum(),
                last.map_or(0, |round| round.penalty(seat)),
                last.map_or(seat, |round| (seat + players - 1 - round.dealer) % players),
                seat,
            )
        })
        .collect();
    ranked.sort_unstable();
    ranked
        .into_iter()
        .zip(1..)
        .map(|((total, _, _, seat), place)| Standing { seat, total, place })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(dealer: Seat, predictions: &[u16], points: &[u16]) -> DifferenzlerRound {
        DifferenzlerRound {
            dealer,
            predictions: predictions.to_vec(),
            points: points.to_vec(),
        }
    }

    fn places(standings: &[Standing]) -> Vec<(Seat, u32, u32)> {
        standings
            .iter()
            .map(|s| (s.seat, s.total, s.place))
            .collect()
    }

    #[test]
    fn a_penalty_is_the_difference_either_way() {
        let round = round(0, &[40, 40, 17], &[25, 55, 17]);
        assert_eq!(
            [round.penalty(0), round.penalty(1), round.penalty(2)],
            [15, 15, 0]
        );
    }

    #[test]
    fn lowest_total_comes_first() {
        let first = round(0, &[50, 50, 50], &[40, 49, 68]);
        let second = round(1, &[50, 50, 50], &[50, 52, 55]);
        assert_eq!(
            places(&standings(&[&first, &second], 3)),
            vec![(1, 3, 1), (0, 10, 2), (2, 23, 3)]
        );
    }

    #[test]
    fn a_tie_goes_to_the_lower_last_penalty() {
        // Both total 10; seat 1 paid less on the last deal.
        let first = round(0, &[50, 50, 0], &[50, 40, 67]);
        let second = round(1, &[50, 50, 0], &[40, 50, 67]);
        let standings = standings(&[&first, &second], 3);
        assert_eq!(places(&standings)[..2], [(1, 10, 1), (0, 10, 2)]);
    }

    #[test]
    fn a_full_tie_goes_by_seat_order_after_the_last_dealer() {
        let last = round(2, &[40, 40, 40, 40], &[40, 40, 40, 37]);
        let tied = round(2, &[40; 4], &[39; 4]);
        let equal = round(2, &[40; 4], &[39; 4]);
        assert_eq!(
            places(&standings(&[&tied, &equal], 4)),
            vec![(3, 2, 1), (0, 2, 2), (1, 2, 3), (2, 2, 4)]
        );
        assert_eq!(standings(&[&last], 4)[3].seat, 3);
    }

    #[test]
    fn before_any_deal_every_total_is_zero_in_seat_order() {
        assert_eq!(
            places(&standings(&[], 3)),
            vec![(0, 0, 1), (1, 0, 2), (2, 0, 3)]
        );
    }
}
