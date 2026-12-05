//! The bracket of a tournament (US-232), without I/O: single elimination of seeded pairs, byes for the top seeds when
//! the number of pairs is not a power of two, and where a winner goes next.

/// A match of the bracket. A seed is a pair's rank (0 is the first to have registered), `None` while that side is not
/// known yet (or is a bye in the first round).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    pub round: u32,
    pub slot: u32,
    pub a: Option<u32>,
    pub b: Option<u32>,
    pub winner: Option<u32>,
}

/// How many rounds the bracket of that many pairs has: the pairs rounded up to a power of two, as an exponent.
pub fn rounds(pairs: u32) -> u32 {
    pairs.max(1).next_power_of_two().trailing_zeros()
}

/// The seeds in the order of the first round's slots, the classic way: seed 0 plays the last seed, and the best seeds
/// meet as late as possible.
fn order(size: u32) -> Vec<u32> {
    let mut order = vec![0];
    let mut half = 1;
    while half < size {
        order = order
            .iter()
            .flat_map(|&seed| [seed, 2 * half - 1 - seed])
            .collect();
        half *= 2;
    }
    order
}

/// Every match of the bracket for `pairs` pairs (at least two), by round then slot. A pair facing a bye has won its first
/// match already, and stands in the second round.
pub fn bracket(pairs: u32) -> Vec<Match> {
    let rounds = rounds(pairs);
    let size = 1u32 << rounds;
    let seeds = order(size);
    let present = |seed: u32| (seed < pairs).then_some(seed);
    let mut matches = Vec::new();
    for round in 0..rounds {
        for slot in 0..size >> (round + 1) {
            let (a, b) = if round == 0 {
                (
                    present(seeds[2 * slot as usize]),
                    present(seeds[2 * slot as usize + 1]),
                )
            } else {
                (None, None)
            };
            let winner = match (a, b) {
                (Some(only), None) | (None, Some(only)) if round == 0 => Some(only),
                _ => None,
            };
            matches.push(Match {
                round,
                slot,
                a,
                b,
                winner,
            });
        }
    }
    // The winners of the byes move on to the second round.
    let byes: Vec<(u32, u32)> = matches
        .iter()
        .filter_map(|m| m.winner.map(|seed| (m.slot, seed)))
        .collect();
    for (slot, seed) in byes {
        let (round, next_slot, is_a) = next(0, slot, rounds).expect("a bracket has a second round");
        let target = matches
            .iter_mut()
            .find(|m| m.round == round && m.slot == next_slot)
            .expect("the next match exists");
        if is_a {
            target.a = Some(seed);
        } else {
            target.b = Some(seed);
        }
    }
    matches
}

/// Where the winner of a match goes: the round, the slot and whether it is the `a` side; `None` after the final.
pub fn next(round: u32, slot: u32, rounds: u32) -> Option<(u32, u32, bool)> {
    (round + 1 < rounds).then_some((round + 1, slot / 2, slot.is_multiple_of(2)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(matches: &[Match], round: u32, slot: u32) -> Match {
        *matches
            .iter()
            .find(|m| m.round == round && m.slot == slot)
            .unwrap()
    }

    #[test]
    fn the_rounds_are_the_pairs_rounded_up_to_a_power_of_two() {
        assert_eq!([2, 3, 4, 5, 8, 9].map(rounds), [1, 2, 2, 3, 3, 4],);
    }

    #[test]
    fn two_pairs_play_one_final() {
        assert_eq!(
            bracket(2),
            [Match {
                round: 0,
                slot: 0,
                a: Some(0),
                b: Some(1),
                winner: None
            }]
        );
    }

    #[test]
    fn four_pairs_meet_one_to_four_and_two_to_three() {
        let matches = bracket(4);
        assert_eq!(matches.len(), 3);
        assert_eq!(
            (at(&matches, 0, 0).a, at(&matches, 0, 0).b),
            (Some(0), Some(3))
        );
        assert_eq!(
            (at(&matches, 0, 1).a, at(&matches, 0, 1).b),
            (Some(1), Some(2))
        );
        assert_eq!((at(&matches, 1, 0).a, at(&matches, 1, 0).b), (None, None));
    }

    #[test]
    fn three_pairs_give_the_first_seed_a_bye() {
        let matches = bracket(3);
        let bye = at(&matches, 0, 0);
        assert_eq!((bye.a, bye.b, bye.winner), (Some(0), None, Some(0)));
        assert_eq!(at(&matches, 0, 1).winner, None);
        // The first seed waits in the final for the winner of the other match.
        assert_eq!(
            (at(&matches, 1, 0).a, at(&matches, 1, 0).b),
            (Some(0), None)
        );
    }

    #[test]
    fn five_pairs_give_three_byes_to_the_top_seeds_and_no_match_two_byes() {
        let matches = bracket(5);
        let byes: Vec<u32> = matches
            .iter()
            .filter(|m| m.round == 0 && m.winner.is_some())
            .map(|m| m.winner.unwrap())
            .collect();
        assert_eq!(byes.len(), 3);
        for seed in &byes {
            assert!(*seed <= 2, "seed {seed} should not have a bye");
        }
        for m in matches.iter().filter(|m| m.round == 0) {
            assert!(m.a.is_some() || m.b.is_some());
        }
        // The only first-round match is between the fourth and fifth seeds.
        assert!(
            matches
                .iter()
                .any(|m| m.round == 0 && m.a == Some(3) && m.b == Some(4))
        );
    }

    #[test]
    fn the_best_seeds_meet_in_the_final() {
        let matches = bracket(8);
        let first: Vec<_> = matches.iter().filter(|m| m.round == 0).collect();
        let half = |seed: u32| {
            first
                .iter()
                .position(|m| m.a == Some(seed) || m.b == Some(seed))
                .unwrap()
                / 2
        };
        assert_ne!(half(0), half(1));
    }

    #[test]
    fn a_winner_goes_to_the_next_round_until_the_final() {
        assert_eq!(next(0, 0, 3), Some((1, 0, true)));
        assert_eq!(next(0, 3, 3), Some((1, 1, false)));
        assert_eq!(next(1, 1, 3), Some((2, 0, false)));
        assert_eq!(next(2, 0, 3), None);
    }
}
