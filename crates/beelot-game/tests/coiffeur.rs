//! Coiffeur Jass (US-221): the contracts, the choice, the play, the slate and the bots.

use beelot_game::card::{DeckKind, Suit, Trump, Variant};
use beelot_game::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurPlay, Order};
use beelot_game::rules::Ranking;

fn all_plays() -> Vec<CoiffeurPlay> {
    let mut plays: Vec<CoiffeurPlay> = Suit::ALL
        .into_iter()
        .map(|suit| CoiffeurPlay::Suit { suit })
        .collect();
    plays.extend([CoiffeurPlay::Obenabe, CoiffeurPlay::Undenufe]);
    for first in [Order::TopDown, Order::BottomUp] {
        plays.push(CoiffeurPlay::Slalom { first });
        plays.push(CoiffeurPlay::Gustav { first });
    }
    plays
}

fn modes(play: CoiffeurPlay) -> Vec<Trump> {
    (0..9).map(|trick| play.mode(trick)).collect()
}

#[test]
fn the_cells_multiply_one_to_ten() {
    assert_eq!(
        CoiffeurCell::ALL.map(CoiffeurCell::multiplier),
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
    );
    assert_eq!(CoiffeurCell::ALL[0], CoiffeurCell::Spades);
    assert_eq!(CoiffeurCell::ALL[3], CoiffeurCell::Hearts);
}

#[test]
fn a_choice_fits_its_cell() {
    let fits = |cell, play| CoiffeurChoice { cell, play }.fits();
    assert!(fits(
        CoiffeurCell::Hearts,
        CoiffeurPlay::Suit { suit: Suit::Hearts }
    ));
    assert!(!fits(
        CoiffeurCell::Hearts,
        CoiffeurPlay::Suit { suit: Suit::Spades }
    ));
    assert!(!fits(CoiffeurCell::Obenabe, CoiffeurPlay::Undenufe));
    assert!(fits(
        CoiffeurCell::Slalom,
        CoiffeurPlay::Slalom {
            first: Order::BottomUp
        }
    ));
    assert!(!fits(
        CoiffeurCell::Slalom,
        CoiffeurPlay::Gustav {
            first: Order::TopDown
        }
    ));
    assert_eq!(all_plays().len(), 10);
    for play in all_plays() {
        assert!(fits(CoiffeurCell::Joker1, play), "{play:?}");
        assert!(fits(CoiffeurCell::Joker2, play), "{play:?}");
    }
}

#[test]
fn slalom_alternates_from_the_chosen_order() {
    use Trump::{BottomUp as U, NoTrumps as O};
    assert_eq!(
        modes(CoiffeurPlay::Slalom {
            first: Order::TopDown
        }),
        [O, U, O, U, O, U, O, U, O]
    );
    assert_eq!(
        modes(CoiffeurPlay::Slalom {
            first: Order::BottomUp
        }),
        [U, O, U, O, U, O, U, O, U]
    );
}

#[test]
fn gustav_turns_after_five_tricks() {
    use Trump::{BottomUp as U, NoTrumps as O};
    assert_eq!(
        modes(CoiffeurPlay::Gustav {
            first: Order::TopDown
        }),
        [O, O, O, O, O, U, U, U, U]
    );
    assert_eq!(
        modes(CoiffeurPlay::Gustav {
            first: Order::BottomUp
        }),
        [U, U, U, U, U, O, O, O, O]
    );
}

#[test]
fn a_suit_obenabe_and_undenufe_keep_their_mode() {
    assert_eq!(
        modes(CoiffeurPlay::Suit {
            suit: Suit::Diamonds
        }),
        [Trump::Diamonds; 9]
    );
    assert_eq!(modes(CoiffeurPlay::Obenabe), [Trump::NoTrumps; 9]);
    assert_eq!(modes(CoiffeurPlay::Undenufe), [Trump::BottomUp; 9]);
}

#[test]
fn the_variant_is_a_four_seat_jass() {
    assert_eq!(
        serde_json::to_string(&Variant::Coiffeur).unwrap(),
        "\"COIFFEUR\""
    );
    assert_eq!(Variant::Coiffeur.deck_kind(), DeckKind::Jass36);
    assert_eq!(Variant::Coiffeur.ranking(), Ranking::Jass);
    assert_eq!(Variant::Coiffeur.seat_count(), 4);
    assert_eq!(Variant::Coiffeur.tricks_per_round(), 9);
    assert!(!Variant::Coiffeur.has_hints());
}

#[test]
fn the_choice_has_its_wire_form() {
    let choice = CoiffeurChoice {
        cell: CoiffeurCell::Joker1,
        play: CoiffeurPlay::Slalom {
            first: Order::BottomUp,
        },
    };
    let json = serde_json::to_string(&choice).unwrap();
    assert_eq!(
        json,
        r#"{"cell":"JOKER1","play":{"kind":"SLALOM","first":"BOTTOM_UP"}}"#
    );
    assert_eq!(
        serde_json::from_str::<CoiffeurChoice>(&json).unwrap(),
        choice
    );
    let suit = serde_json::to_string(&CoiffeurPlay::Suit { suit: Suit::Hearts }).unwrap();
    assert_eq!(suit, r#"{"kind":"SUIT","suit":"HEARTS"}"#);
}
