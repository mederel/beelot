//! Finds the announcements of a hand and the best of a round's declarations (US-060). Carrés come
//! first: sequences are formed from the cards left over, so a card counts in one announcement at
//! most.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::card::{Card, Rank, Seat, Suit, Trump, Variant};

/// The order of sequences, whatever the trump; also the order of top cards when announcements are
/// compared.
const SEQUENCE_ORDER: [Rank; 8] = [
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
    Rank::Ace,
];

const CARRE_VALUES: [(Rank, i32); 6] = [
    (Rank::Jack, 200),
    (Rank::Nine, 150),
    (Rank::Ace, 100),
    (Rank::Ten, 100),
    (Rank::King, 100),
    (Rank::Queen, 100),
];

/// Under no trumps, carrés follow the plain card order (US-063).
const NO_TRUMPS_CARRE_VALUES: [(Rank, i32); 6] = [
    (Rank::Ace, 200),
    (Rank::Ten, 150),
    (Rank::King, 100),
    (Rank::Queen, 100),
    (Rank::Jack, 100),
    (Rank::Nine, 100),
];

/// Bazar Blot's four of a kind in a suit contract, strongest first (US-216).
const BAZAR_CARRE_VALUES: [(Rank, i32); 6] = [
    (Rank::Jack, 200),
    (Rank::Nine, 140),
    (Rank::Ace, 110),
    (Rank::Ten, 100),
    (Rank::King, 100),
    (Rank::Queen, 100),
];

/// Bazar Blot's four of a kind under no trumps, strongest first; four nines score nothing.
const BAZAR_NO_TRUMPS_CARRE_VALUES: [(Rank, i32); 5] = [
    (Rank::Ace, 190),
    (Rank::Ten, 100),
    (Rank::King, 100),
    (Rank::Queen, 100),
    (Rank::Jack, 100),
];

/// The Jass games' order of sequences, from the 6 (US-220).
const JASS_SEQUENCE_ORDER: [Rank; 9] = [
    Rank::Six,
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
    Rank::Ace,
];

/// The Jass games' four of a kind (US-220), strongest first: four 9s are no Weis.
const JASS_CARRE_VALUES: [(Rank, i32); 5] = [
    (Rank::Jack, 200),
    (Rank::Ace, 100),
    (Rank::King, 100),
    (Rank::Queen, 100),
    (Rank::Ten, 100),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AnnouncementKind {
    Tierce,
    Cinquante,
    Cent,
    Carre,
}

/// A tierce, cinquante, cent or carré. A sequence lists its cards from the lowest; a carré has no
/// suit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Announcement {
    pub kind: AnnouncementKind,
    pub cards: Vec<Card>,
    pub value: i32,
    pub suit: Option<Suit>,
}

impl Announcement {
    /// The highest card, in the order A, K, Q, J, 10, 9, 8, 7; the first one on a tie.
    pub fn top_card(&self) -> Card {
        let mut top = self.cards[0];
        for &card in &self.cards[1..] {
            if rank_height(card.rank) > rank_height(top.rank) {
                top = card;
            }
        }
        top
    }
}

/// A seat's declared announcements.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declared {
    pub seat: Seat,
    pub announcements: Vec<Announcement>,
}

/// Every announcement of the hand, strongest first; carrés are worth more in other ranks under no
/// trumps.
pub fn find(hand: &[Card], trump: Trump) -> Vec<Announcement> {
    find_for(Variant::Contree, hand, trump)
}

/// The four of a kind that score in `variant` under `trump`, strongest first.
fn carre_values(variant: Variant, trump: Trump) -> &'static [(Rank, i32)] {
    if variant == Variant::Schieber {
        return &JASS_CARRE_VALUES;
    }
    match (variant == Variant::BazarBlot, trump == Trump::NoTrumps) {
        (true, true) => &BAZAR_NO_TRUMPS_CARRE_VALUES,
        (true, false) => &BAZAR_CARRE_VALUES,
        (false, true) => &NO_TRUMPS_CARRE_VALUES,
        (false, false) => &CARRE_VALUES,
    }
}

/// Every announcement of the hand in `variant`, strongest first: Bazar Blot has its own four of a kind (US-216).
pub fn find_for(variant: Variant, hand: &[Card], trump: Trump) -> Vec<Announcement> {
    let mut found = Vec::new();
    let mut left: Vec<Card> = hand.to_vec();
    for &(rank, value) in carre_values(variant, trump) {
        let four: Vec<Card> = left.iter().copied().filter(|c| c.rank == rank).collect();
        if four.len() == 4 {
            left.retain(|card| !four.contains(card));
            found.push(Announcement {
                kind: AnnouncementKind::Carre,
                cards: four,
                value,
                suit: None,
            });
        }
    }
    let jass = variant == Variant::Schieber;
    let order: &[Rank] = if jass {
        &JASS_SEQUENCE_ORDER
    } else {
        &SEQUENCE_ORDER
    };
    for suit in Suit::ALL {
        let mut run = Vec::new();
        for &rank in order {
            let card = Card::new(rank, suit);
            if left.contains(&card) {
                run.push(card);
            } else {
                add_run(&mut found, std::mem::take(&mut run), suit, jass);
            }
        }
        add_run(&mut found, run, suit, jass);
    }
    found.sort_by(|a, b| compare_for(variant, a, b, trump).reverse());
    found
}

/// A run of the hand: in the Jass games, a run of 8 or 9 counts as a run of 5, from the top, and a run of 3 or 4.
fn add_run(found: &mut Vec<Announcement>, mut run: Vec<Card>, suit: Suit, jass: bool) {
    if jass && run.len() >= 8 {
        let top = run.split_off(run.len() - 5);
        add_sequence(found, top, suit);
    }
    add_sequence(found, run, suit);
}

fn compare_for(variant: Variant, a: &Announcement, b: &Announcement, trump: Trump) -> Ordering {
    if variant == Variant::Schieber {
        compare_jass_strength(a, b, trump)
    } else if variant == Variant::BazarBlot {
        compare_bazar_strength(a, b, trump)
    } else if variant == Variant::Pilotta {
        compare_pilotta_strength(a, b, trump)
    } else {
        compare_strength(a, b, Some(trump))
    }
}

/// Bazar Blot, weakest first: the value; at an equal value, four of a kind beats a sequence; then the top card (four of
/// a kind in their own order: J, 9, A, 10, K, Q in a suit contract, A, 10, K, Q, J under no trumps); then a sequence in
/// trumps.
pub fn compare_bazar_strength(a: &Announcement, b: &Announcement, trump: Trump) -> Ordering {
    compare_value_kind_height(Variant::BazarBlot, a, b, trump)
        .then(in_trump(a, trump).cmp(&in_trump(b, trump)))
}

/// Pilotta (US-217), weakest first: as Bazar Blot, but a longer sequence beats a shorter one of the same value (six in
/// a row beat five), before the top card. A tie that the trump suit does not break is left equal: [`best_seat_for`]
/// then gives no seat.
pub fn compare_pilotta_strength(a: &Announcement, b: &Announcement, trump: Trump) -> Ordering {
    compare_value_kind_height(Variant::Pilotta, a, b, trump)
        .then(in_trump(a, trump).cmp(&in_trump(b, trump)))
}

/// The Jass games (US-220), weakest first: a sequence of 3, of 4, four 10s, Queens, Kings, Aces, a sequence of 5 or
/// more, four Jacks. Between sequences of the same standing, the longer wins, then the higher top card (in Undenufe,
/// the lower), then the one in trumps. Declaring first, the last tie-break, is left to [`best_seat_for`].
pub fn compare_jass_strength(a: &Announcement, b: &Announcement, trump: Trump) -> Ordering {
    let standing = |weis: &Announcement| -> i32 {
        if weis.kind == AnnouncementKind::Carre {
            match weis.cards[0].rank {
                Rank::Ten => 2,
                Rank::Queen => 3,
                Rank::King => 4,
                Rank::Ace => 5,
                _ => 7,
            }
        } else {
            match weis.cards.len() {
                3 => 0,
                4 => 1,
                _ => 6,
            }
        }
    };
    let sequence = |weis: &Announcement| weis.kind != AnnouncementKind::Carre;
    let length = |weis: &Announcement| if sequence(weis) { weis.cards.len() } else { 0 };
    let height = |weis: &Announcement| -> i32 {
        if !sequence(weis) {
            return 0;
        }
        let top = weis
            .cards
            .iter()
            .map(|card| jass_height(card.rank))
            .max()
            .unwrap_or(0);
        if trump == Trump::BottomUp { -top } else { top }
    };
    standing(a)
        .cmp(&standing(b))
        .then(length(a).cmp(&length(b)))
        .then(height(a).cmp(&height(b)))
        .then(in_trump(a, trump).cmp(&in_trump(b, trump)))
}

fn jass_height(rank: Rank) -> i32 {
    JASS_SEQUENCE_ORDER
        .iter()
        .position(|&r| r == rank)
        .map_or(-1, |index| index as i32)
}

fn in_trump(announcement: &Announcement, trump: Trump) -> bool {
    let trump_suit = trump.suit();
    trump_suit.is_some() && announcement.suit == trump_suit
}

/// The value; at an equal value, four of a kind beats a sequence; in Pilotta, the longer sequence; then the top card
/// (four of a kind in the order of `variant`'s values).
fn compare_value_kind_height(
    variant: Variant,
    a: &Announcement,
    b: &Announcement,
    trump: Trump,
) -> Ordering {
    let carre = |announcement: &Announcement| announcement.kind == AnnouncementKind::Carre;
    let length = |announcement: &Announcement| {
        if variant == Variant::Pilotta && !carre(announcement) {
            announcement.cards.len()
        } else {
            0
        }
    };
    let height = |announcement: &Announcement| {
        if carre(announcement) {
            let order = carre_values(variant, trump);
            let rank = announcement.cards[0].rank;
            order
                .iter()
                .position(|&(r, _)| r == rank)
                .map_or(-1, |index| (order.len() - index) as i32)
        } else {
            rank_height(announcement.top_card().rank)
        }
    };
    a.value
        .cmp(&b.value)
        .then(carre(a).cmp(&carre(b)))
        .then(length(a).cmp(&length(b)))
        .then(height(a).cmp(&height(b)))
}

/// Weakest first: the value, then the length of the run (a carré counts 4), then the top card,
/// then the trump suit, which only counts in a suit contract. Declaring first, the last tie-break,
/// depends on the round and is left to [`best_seat`].
pub fn compare_strength(a: &Announcement, b: &Announcement, trump: Option<Trump>) -> Ordering {
    let trump_suit = trump.and_then(Trump::suit);
    let in_trump =
        |announcement: &Announcement| trump_suit.is_some() && announcement.suit == trump_suit;
    a.value
        .cmp(&b.value)
        .then(a.cards.len().cmp(&b.cards.len()))
        .then(rank_height(a.top_card().rank).cmp(&rank_height(b.top_card().rank)))
        .then(in_trump(a).cmp(&in_trump(b)))
}

/// The seat holding the strongest announcement; on a full tie, the one that declared first.
pub fn best_seat(in_declaration_order: &[Declared], trump: Trump) -> Option<Seat> {
    best_seat_for(Variant::Contree, in_declaration_order, trump)
}

/// [`best_seat`] with the order of `variant`'s announcements. In Pilotta (US-217), when the strongest announcements of
/// the two teams are equal, no seat is best: neither team scores.
pub fn best_seat_for(
    variant: Variant,
    in_declaration_order: &[Declared],
    trump: Trump,
) -> Option<Seat> {
    let mut best: Option<(Seat, &Announcement)> = None;
    for declared in in_declaration_order {
        for announcement in &declared.announcements {
            let stronger = best.is_none_or(|(_, current)| {
                compare_for(variant, announcement, current, trump) == Ordering::Greater
            });
            if stronger {
                best = Some((declared.seat, announcement));
            }
        }
    }
    let (seat, strongest) = best?;
    let tied_by_the_other_team = variant == Variant::Pilotta
        && in_declaration_order.iter().any(|declared| {
            declared.seat % 2 != seat % 2
                && declared.announcements.iter().any(|announcement| {
                    compare_for(variant, announcement, strongest, trump) == Ordering::Equal
                })
        });
    (!tied_by_the_other_team).then_some(seat)
}

pub fn rank_height(rank: Rank) -> i32 {
    SEQUENCE_ORDER
        .iter()
        .position(|&r| r == rank)
        .map_or(-1, |index| index as i32)
}

fn add_sequence(found: &mut Vec<Announcement>, run: Vec<Card>, suit: Suit) {
    if run.len() < 3 {
        return;
    }
    let (kind, value) = match run.len() {
        3 => (AnnouncementKind::Tierce, 20),
        4 => (AnnouncementKind::Cinquante, 50),
        _ => (AnnouncementKind::Cent, 100),
    };
    found.push(Announcement {
        kind,
        cards: run,
        value,
        suit: Some(suit),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{Rank, Rank::*, Suit::*};

    fn card(rank: Rank, suit: Suit) -> Card {
        Card::new(rank, suit)
    }

    fn single(hand: &[Card]) -> Announcement {
        let found = find(hand, Trump::AllTrumps);
        assert_eq!(found.len(), 1, "announcements in {hand:?}: {found:?}");
        found.into_iter().next().unwrap()
    }

    fn carre(rank: Rank) -> Announcement {
        single(&[
            card(rank, Clubs),
            card(rank, Diamonds),
            card(rank, Hearts),
            card(rank, Spades),
        ])
    }

    fn assert_carre(rank: Rank, value: i32) {
        let carre = carre(rank);
        assert_eq!(carre.kind, AnnouncementKind::Carre, "{rank:?}");
        assert_eq!(carre.value, value, "{rank:?}");
    }

    #[test]
    fn carres_score_by_rank() {
        assert_carre(Jack, 200);
        assert_carre(Nine, 150);
        for rank in [Ace, Ten, King, Queen] {
            assert_carre(rank, 100);
        }
    }

    #[test]
    fn the_moroccan_announcements_table_is_the_classic_one() {
        // US-225, rasderb.com read in full: tierce 20, quarte 50, cent and more 100; carré of
        // jacks 200, of nines 150, of the other scoring ranks 100, none of eights or sevens.
        // Sequences run in the order 7, 8, 9, 10, jack, queen, king, ace.
        let tierce = single(&[card(Ten, Clubs), card(Jack, Clubs), card(Queen, Clubs)]);
        assert_eq!((tierce.kind, tierce.value), (AnnouncementKind::Tierce, 20));
        let cinquante = single(&[
            card(Nine, Clubs),
            card(Ten, Clubs),
            card(Jack, Clubs),
            card(Queen, Clubs),
        ]);
        assert_eq!(
            (cinquante.kind, cinquante.value),
            (AnnouncementKind::Cinquante, 50)
        );
        let cent = single(&[
            card(Eight, Clubs),
            card(Nine, Clubs),
            card(Ten, Clubs),
            card(Jack, Clubs),
            card(Queen, Clubs),
        ]);
        assert_eq!((cent.kind, cent.value), (AnnouncementKind::Cent, 100));
        assert_carre(Jack, 200);
        assert_carre(Nine, 150);
        assert_carre(Ace, 100);
        assert_carre(Ten, 100);
        assert_carre(King, 100);
        assert_carre(Queen, 100);
    }

    #[test]
    fn carres_of_eights_and_sevens_dont_count() {
        assert!(
            find(
                &[
                    card(Eight, Clubs),
                    card(Eight, Diamonds),
                    card(Eight, Hearts),
                    card(Eight, Spades),
                    card(Seven, Clubs),
                    card(Seven, Diamonds),
                    card(Seven, Hearts),
                    card(Seven, Spades),
                ],
                Trump::AllTrumps
            )
            .is_empty()
        );
    }

    #[test]
    fn sequences_by_length() {
        let tierce = single(&[
            card(Eight, Hearts),
            card(Nine, Hearts),
            card(Ten, Hearts),
            card(Ace, Clubs),
        ]);
        assert_eq!(tierce.kind, AnnouncementKind::Tierce);
        assert_eq!(tierce.value, 20);
        assert_eq!(tierce.top_card(), card(Ten, Hearts));
        assert_eq!(tierce.suit, Some(Hearts));

        let cinquante = single(&[
            card(Nine, Spades),
            card(Ten, Spades),
            card(Jack, Spades),
            card(Queen, Spades),
        ]);
        assert_eq!(cinquante.kind, AnnouncementKind::Cinquante);
        assert_eq!(cinquante.value, 50);

        let cent = single(&[
            card(Seven, Diamonds),
            card(Eight, Diamonds),
            card(Nine, Diamonds),
            card(Ten, Diamonds),
            card(Jack, Diamonds),
        ]);
        assert_eq!(cent.kind, AnnouncementKind::Cent);
        assert_eq!(cent.value, 100);

        let all_clubs: Vec<Card> = [Seven, Eight, Nine, Ten, Jack, Queen, King, Ace]
            .map(|rank| card(rank, Clubs))
            .to_vec();
        let eight = single(&all_clubs);
        assert_eq!(eight.kind, AnnouncementKind::Cent);
        assert_eq!(eight.cards.len(), 8);
        assert_eq!(eight.top_card(), card(Ace, Clubs));
    }

    #[test]
    fn sequences_follow_the_natural_order_whatever_the_trump() {
        assert_eq!(
            single(&[card(Nine, Hearts), card(Ten, Hearts), card(Jack, Hearts)]).kind,
            AnnouncementKind::Tierce
        );
        assert_eq!(
            single(&[card(Queen, Hearts), card(King, Hearts), card(Ace, Hearts)]).top_card(),
            card(Ace, Hearts)
        );
    }

    #[test]
    fn carre_takes_a_card_a_sequence_would_use() {
        let found = find(
            &[
                card(King, Clubs),
                card(King, Diamonds),
                card(King, Hearts),
                card(King, Spades),
                card(Queen, Hearts),
                card(Jack, Hearts),
            ],
            Trump::AllTrumps,
        );

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, AnnouncementKind::Carre);
        assert_eq!(found[0].suit, None);
    }

    #[test]
    fn several_announcements_in_one_hand() {
        let found = find(
            &[
                card(Seven, Spades),
                card(Eight, Spades),
                card(Nine, Spades),
                card(Jack, Diamonds),
                card(Queen, Diamonds),
                card(King, Diamonds),
                card(Ace, Clubs),
                card(Seven, Hearts),
            ],
            Trump::AllTrumps,
        );

        assert_eq!(found.len(), 2);
        assert_eq!(found[0].top_card(), card(King, Diamonds));
        assert_eq!(found[1].top_card(), card(Nine, Spades));
    }

    #[test]
    fn strength_order() {
        let cent_to_the_jack = single(&[
            card(Seven, Diamonds),
            card(Eight, Diamonds),
            card(Nine, Diamonds),
            card(Ten, Diamonds),
            card(Jack, Diamonds),
        ]);
        let carre_of_kings = carre(King);
        let carre_of_jacks = carre(Jack);
        let tierce_to_the_ace = single(&[card(Queen, Clubs), card(King, Clubs), card(Ace, Clubs)]);
        let tierce_to_the_king =
            single(&[card(Jack, Clubs), card(Queen, Clubs), card(King, Clubs)]);
        let trump_tierce_to_the_king =
            single(&[card(Jack, Hearts), card(Queen, Hearts), card(King, Hearts)]);
        let strength =
            |a: &Announcement, b: &Announcement| compare_strength(a, b, Some(Trump::Hearts));

        assert_eq!(
            strength(&cent_to_the_jack, &carre_of_kings),
            Ordering::Greater
        );
        assert_eq!(
            strength(&tierce_to_the_ace, &tierce_to_the_king),
            Ordering::Greater
        );
        assert_eq!(
            strength(&trump_tierce_to_the_king, &tierce_to_the_king),
            Ordering::Greater
        );
        assert_eq!(
            strength(&carre_of_jacks, &cent_to_the_jack),
            Ordering::Greater
        );
    }

    #[test]
    fn best_seat_picks_the_strongest_and_the_first_on_a_tie() {
        let clubs_tierce = single(&[card(Jack, Clubs), card(Queen, Clubs), card(King, Clubs)]);
        let diamonds_tierce = single(&[
            card(Jack, Diamonds),
            card(Queen, Diamonds),
            card(King, Diamonds),
        ]);
        let cinquante = single(&[
            card(Nine, Spades),
            card(Ten, Spades),
            card(Jack, Spades),
            card(Queen, Spades),
        ]);
        let first = Declared {
            seat: 1,
            announcements: vec![clubs_tierce],
        };
        let second = Declared {
            seat: 2,
            announcements: vec![diamonds_tierce],
        };
        let third = Declared {
            seat: 3,
            announcements: vec![cinquante],
        };

        assert_eq!(
            best_seat(&[first.clone(), second.clone()], Trump::Hearts),
            Some(1)
        );
        assert_eq!(best_seat(&[first, second, third], Trump::Hearts), Some(3));
        assert_eq!(best_seat(&[], Trump::Hearts), None);
    }

    fn assert_carre_in(rank: Rank, value: i32, trump: Trump) {
        let found = find(
            &[
                card(rank, Clubs),
                card(rank, Diamonds),
                card(rank, Hearts),
                card(rank, Spades),
            ],
            trump,
        );
        assert_eq!(found.len(), 1, "{rank:?} {trump:?}");
        assert_eq!(found[0].value, value, "{rank:?} {trump:?}");
    }

    #[test]
    fn no_trumps_carres() {
        assert_carre_in(Ace, 200, Trump::NoTrumps);
        assert_carre_in(Ten, 150, Trump::NoTrumps);
        assert_carre_in(Nine, 100, Trump::NoTrumps);
        assert_carre_in(Jack, 100, Trump::NoTrumps);
        assert_carre_in(Jack, 200, Trump::AllTrumps);
        assert_carre_in(Nine, 150, Trump::AllTrumps);
    }

    #[test]
    fn no_trump_tie_break_outside_suit_contracts() {
        let clubs_tierce = single(&[card(Queen, Clubs), card(King, Clubs), card(Ace, Clubs)]);
        let hearts_tierce = single(&[card(Queen, Hearts), card(King, Hearts), card(Ace, Hearts)]);
        let declared = [
            Declared {
                seat: 1,
                announcements: vec![clubs_tierce],
            },
            Declared {
                seat: 2,
                announcements: vec![hearts_tierce],
            },
        ];

        assert_eq!(best_seat(&declared, Trump::AllTrumps), Some(1));
        assert_eq!(best_seat(&declared, Trump::NoTrumps), Some(1));
        assert_eq!(best_seat(&declared, Trump::Hearts), Some(2));
    }
}
