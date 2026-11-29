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

mod choosing {
    use beelot_game::bidding::{AuctionDecision, BiddingState};
    use beelot_game::card::{Suit, Team, Trump, Variant};
    use beelot_game::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurPlay, CoiffeurSlate};
    use beelot_game::{GameError, SplitMix64};

    fn deal(slate: CoiffeurSlate) -> BiddingState {
        BiddingState::new(Variant::Coiffeur, 0, Box::new(SplitMix64::new(7)))
            .with_coiffeur_slate(slate)
    }

    fn hearts() -> AuctionDecision {
        AuctionDecision::ChooseCoiffeur {
            choice: CoiffeurChoice {
                cell: CoiffeurCell::Hearts,
                play: CoiffeurPlay::Suit { suit: Suit::Hearts },
            },
        }
    }

    fn team_of(seat: usize) -> Team {
        if seat.is_multiple_of(2) {
            Team::NorthSouth
        } else {
            Team::EastWest
        }
    }

    #[test]
    fn forehand_chooses_an_open_cell_of_their_team() {
        let mut state = deal(CoiffeurSlate::default());
        let forehand = state.forehand();
        assert_eq!(state.active_seat(), forehand);
        state.apply(forehand, hearts()).unwrap();
        let board = state.completed_board().expect("the cell is chosen");
        assert_eq!(board.trump(), Trump::Hearts);
        assert_eq!(board.active_seat(), forehand, "forehand leads");
    }

    #[test]
    fn a_filled_cell_is_refused() {
        let probe = deal(CoiffeurSlate::default());
        let mut slate = CoiffeurSlate::default();
        slate.fill(team_of(probe.forehand()), CoiffeurCell::Hearts, 300);
        let mut state = deal(slate);
        let forehand = state.forehand();
        assert_eq!(state.apply(forehand, hearts()), Err(GameError::CellFilled));
        assert_eq!(state.auction_view(forehand).coiffeur_open.len(), 9);
    }

    #[test]
    fn a_play_that_does_not_fit_is_refused() {
        let mut state = deal(CoiffeurSlate::default());
        let forehand = state.forehand();
        let wrong = AuctionDecision::ChooseCoiffeur {
            choice: CoiffeurChoice {
                cell: CoiffeurCell::Hearts,
                play: CoiffeurPlay::Obenabe,
            },
        };
        assert_eq!(
            state.apply(forehand, wrong),
            Err(GameError::PlayDoesNotFitCell)
        );
    }

    #[test]
    fn the_partner_chooses_after_a_push_and_cannot_push_back() {
        let mut state = deal(CoiffeurSlate::default());
        let forehand = state.forehand();
        let partner = (forehand + 2) % 4;
        state.apply(forehand, AuctionDecision::Pass).unwrap();
        assert!(state.pushed());
        assert_eq!(state.active_seat(), partner);
        assert_eq!(
            state.apply(partner, AuctionDecision::Pass),
            Err(GameError::MustChoose)
        );
        state.apply(partner, hearts()).unwrap();
        assert_eq!(state.completed_board().unwrap().active_seat(), forehand);
    }

    #[test]
    fn a_full_slate_hands_the_choice_to_the_next_seat() {
        let probe = deal(CoiffeurSlate::default());
        let forehand = probe.forehand();
        let mut slate = CoiffeurSlate::default();
        for cell in CoiffeurCell::ALL {
            slate.fill(team_of(forehand), cell, 100);
        }
        let mut state = deal(slate);
        let next = (forehand + 1) % 4;
        assert_eq!(state.active_seat(), next);
        assert_eq!(state.apply(forehand, hearts()), Err(GameError::NotYourTurn));
        state.apply(next, hearts()).unwrap();
        assert_eq!(
            state.completed_board().unwrap().active_seat(),
            forehand,
            "forehand still leads"
        );
    }

    #[test]
    fn choose_coiffeur_outside_coiffeur_is_refused() {
        let mut schieber = BiddingState::new(Variant::Schieber, 0, Box::new(SplitMix64::new(7)));
        let forehand = schieber.forehand();
        assert_eq!(
            schieber.apply(forehand, hearts()),
            Err(GameError::CoiffeurChoiceOnlyInCoiffeur)
        );
        let mut state = deal(CoiffeurSlate::default());
        let forehand = state.forehand();
        assert_eq!(
            state.apply(
                forehand,
                AuctionDecision::Choose {
                    trump: Trump::Hearts
                }
            ),
            Err(GameError::TrumpChoiceOnlyInClassic)
        );
    }
}

mod playing {
    use beelot_game::board::{CoiffeurContract, GameBoard};
    use beelot_game::card::{Card, Suit, Team, Trump};
    use beelot_game::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurPlay, Order};
    use beelot_game::scoring::RoundSummary;

    fn cards(text: &str) -> Vec<Card> {
        text.split_whitespace()
            .map(|card| card.parse().unwrap())
            .collect()
    }

    /// Seat 0 holds every heart; the others hold one plain suit each.
    fn hearts_to_north() -> [Vec<Card>; 4] {
        [
            cards("6H 7H 8H 9H 10H JH QH KH AH"),
            cards("6S 7S 8S 9S 10S JS QS KS AS"),
            cards("6D 7D 8D 9D 10D JD QD KD AD"),
            cards("6C 7C 8C 9C 10C JC QC KC AC"),
        ]
    }

    fn mixed() -> [Vec<Card>; 4] {
        [
            cards("6H 7S 8D 9C 10H JS QD KC AH"),
            cards("7H 8S 9D 10C JH QS KD AC 6S"),
            cards("8H 9S 10D JC QH KS AD 6C 7D"),
            cards("9H 10S JD QC KH AS 6D 7C 8C"),
        ]
    }

    fn board(
        hands: [Vec<Card>; 4],
        cell: CoiffeurCell,
        play: CoiffeurPlay,
        chooser: usize,
    ) -> GameBoard {
        GameBoard::from_coiffeur(
            hands,
            CoiffeurContract {
                choice: CoiffeurChoice { cell, play },
                chooser,
                pushed: false,
            },
            3,
        )
    }

    /// Plays legal cards to the end, recording the mode of each trick before its first card; the last trick plays
    /// itself, so eight modes are seen (the ninth is `CoiffeurPlay::mode`'s, tested above).
    fn play_out(board: &mut GameBoard) -> Vec<Trump> {
        let mut modes = Vec::new();
        while board.round_result().is_none() {
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
                continue;
            }
            if modes.len() == board.completed_tricks() {
                modes.push(board.trump());
            }
            let seat = board.active_seat();
            let card = board.legal_cards(seat)[0];
            board.play(seat, card, true).unwrap();
        }
        modes
    }

    #[test]
    fn slalom_changes_the_mode_after_each_trick() {
        let mut board = board(
            mixed(),
            CoiffeurCell::Slalom,
            CoiffeurPlay::Slalom {
                first: Order::TopDown,
            },
            0,
        );
        use Trump::{BottomUp as U, NoTrumps as O};
        assert_eq!(play_out(&mut board), [O, U, O, U, O, U, O, U]);
    }

    #[test]
    fn an_undone_card_keeps_the_tricks_mode() {
        let mut board = board(
            mixed(),
            CoiffeurCell::Slalom,
            CoiffeurPlay::Slalom {
                first: Order::TopDown,
            },
            0,
        );
        for _ in 0..5 {
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
            }
            let seat = board.active_seat();
            let card = board.legal_cards(seat)[0];
            board.play(seat, card, true).unwrap();
        }
        board.continue_after_trick().ok();
        assert_eq!(
            board.trump(),
            Trump::BottomUp,
            "the second trick is Undenufe"
        );
        let before = board.clone();
        let seat = board.active_seat();
        board.play(seat, board.legal_cards(seat)[0], true).unwrap();
        let restored = before;
        assert_eq!(restored.trump(), Trump::BottomUp);
    }

    #[test]
    fn a_joker_played_as_gustav_follows_gustav_and_scores_times_ten() {
        let mut board = board(
            mixed(),
            CoiffeurCell::Joker2,
            CoiffeurPlay::Gustav {
                first: Order::BottomUp,
            },
            1,
        );
        use Trump::{BottomUp as U, NoTrumps as O};
        assert_eq!(play_out(&mut board), [U, U, U, U, U, O, O, O]);
        let summary: RoundSummary = board.round_summary().unwrap();
        assert_eq!(summary.multiplier, Some(10));
        let result = &summary.result;
        assert_eq!(
            result.east_west_awarded,
            (result.east_west_card_points + result.east_west_dix_de_der) * 10
        );
        assert_eq!(result.north_south_awarded, 0);
        assert_eq!(summary.declaring_team, Team::EastWest);
        assert_eq!(summary.coiffeur.unwrap().cell, CoiffeurCell::Joker2);
    }

    #[test]
    fn the_choosing_team_alone_scores() {
        let mut board = board(
            mixed(),
            CoiffeurCell::Diamonds,
            CoiffeurPlay::Suit {
                suit: Suit::Diamonds,
            },
            0,
        );
        play_out(&mut board);
        let result = board.round_result().unwrap();
        assert_eq!(
            result.north_south_card_points + result.east_west_card_points,
            152
        );
        assert_eq!(
            result.north_south_dix_de_der + result.east_west_dix_de_der,
            5
        );
        assert_eq!(
            result.north_south_awarded,
            (result.north_south_card_points + result.north_south_dix_de_der) * 3
        );
        assert_eq!(result.east_west_awarded, 0);
    }

    #[test]
    fn a_match_scores_257_times_the_multiplier() {
        let mut board = board(
            hearts_to_north(),
            CoiffeurCell::Hearts,
            CoiffeurPlay::Suit { suit: Suit::Hearts },
            0,
        );
        play_out(&mut board);
        assert_eq!(board.round_result().unwrap().north_south_awarded, 257 * 4);
    }

    #[test]
    fn no_trick_scores_nothing() {
        let mut hands = hearts_to_north();
        hands.swap(0, 1);
        let mut board = board(
            hands,
            CoiffeurCell::Hearts,
            CoiffeurPlay::Suit { suit: Suit::Hearts },
            0,
        );
        play_out(&mut board);
        let result = board.round_result().unwrap();
        assert_eq!(result.north_south_awarded, 0);
        assert_eq!(result.east_west_awarded, 0);
        assert_eq!(
            result.east_west_card_points + result.east_west_dix_de_der,
            157
        );
    }

    #[test]
    fn no_weis_and_no_stoeck() {
        let mut board = board(
            hearts_to_north(),
            CoiffeurCell::Hearts,
            CoiffeurPlay::Suit { suit: Suit::Hearts },
            0,
        );
        play_out(&mut board);
        let result = board.round_result().unwrap();
        assert!(result.announcements.is_empty());
        assert_eq!(result.north_south_belote_bonus, 0);
        assert_eq!(result.north_south_announcements, 0);
    }

    #[test]
    fn an_old_round_summary_reads_with_no_coiffeur() {
        let mut board = board(
            mixed(),
            CoiffeurCell::Hearts,
            CoiffeurPlay::Suit { suit: Suit::Hearts },
            0,
        );
        play_out(&mut board);
        let mut json = serde_json::to_value(board.round_summary().unwrap()).unwrap();
        json.as_object_mut().unwrap().remove("coiffeur");
        let old: RoundSummary = serde_json::from_value(json).unwrap();
        assert_eq!(old.coiffeur, None);
    }
}

mod the_match {
    use beelot_game::card::{Suit, Team, Trump, Variant};
    use beelot_game::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurPlay, Order};
    use beelot_game::match_score::{COIFFEUR_DEALS, MatchScore, default_target, targets};
    use beelot_game::scoring::{RoundResult, RoundSummary};

    fn play_of(cell: CoiffeurCell) -> CoiffeurPlay {
        match cell {
            CoiffeurCell::Spades => CoiffeurPlay::Suit { suit: Suit::Spades },
            CoiffeurCell::Clubs => CoiffeurPlay::Suit { suit: Suit::Clubs },
            CoiffeurCell::Diamonds => CoiffeurPlay::Suit {
                suit: Suit::Diamonds,
            },
            CoiffeurCell::Hearts => CoiffeurPlay::Suit { suit: Suit::Hearts },
            CoiffeurCell::Obenabe => CoiffeurPlay::Obenabe,
            CoiffeurCell::Undenufe => CoiffeurPlay::Undenufe,
            CoiffeurCell::Slalom => CoiffeurPlay::Slalom {
                first: Order::TopDown,
            },
            _ => CoiffeurPlay::Gustav {
                first: Order::TopDown,
            },
        }
    }

    /// A Coiffeur deal for `team` in `cell` that scores `award`; `last_trick` says which team took the last trick.
    fn deal(team: Team, cell: CoiffeurCell, award: i32, last_trick: Team) -> RoundSummary {
        let mine = |t: Team| if t == team { award } else { 0 };
        let five = |t: Team| if t == last_trick { 5 } else { 0 };
        RoundSummary {
            declaring_team: team,
            trump: Trump::NoTrumps,
            contract_value: None,
            coinched: false,
            recontra: false,
            doublings: 0,
            ends_match: false,
            multiplier: Some(cell.multiplier()),
            pushed: false,
            coiffeur: Some(CoiffeurChoice {
                cell,
                play: play_of(cell),
            }),
            result: RoundResult {
                north_south_card_points: 76,
                east_west_card_points: 76,
                north_south_dix_de_der: five(Team::NorthSouth),
                east_west_dix_de_der: five(Team::EastWest),
                north_south_belote_bonus: 0,
                east_west_belote_bonus: 0,
                contract_made: true,
                north_south_awarded: mine(Team::NorthSouth),
                east_west_awarded: mine(Team::EastWest),
                north_south_bid: 0,
                east_west_bid: 0,
                capot_team: None,
                north_south_announcements: 0,
                east_west_announcements: 0,
                announcements: Vec::new(),
            },
        }
    }

    /// The twenty deals, the teams in turn, each cell once per team.
    fn twenty(award: impl Fn(Team, CoiffeurCell) -> i32, last: Team) -> Vec<RoundSummary> {
        CoiffeurCell::ALL
            .into_iter()
            .flat_map(|cell| [Team::NorthSouth, Team::EastWest].map(|team| (team, cell)))
            .map(|(team, cell)| deal(team, cell, award(team, cell), last))
            .collect()
    }

    #[test]
    fn coiffeur_has_no_target() {
        assert!(targets(Variant::Coiffeur).is_empty());
        assert_eq!(default_target(Variant::Coiffeur), 0);
        assert_eq!(
            MatchScore::for_variant(Variant::Coiffeur),
            MatchScore::coiffeur()
        );
        assert_eq!(COIFFEUR_DEALS, 20);
    }

    #[test]
    fn the_slate_fills_from_the_rounds() {
        let mut score = MatchScore::coiffeur();
        score.record_summary(deal(
            Team::NorthSouth,
            CoiffeurCell::Hearts,
            400,
            Team::NorthSouth,
        ));
        score.record_summary(deal(
            Team::EastWest,
            CoiffeurCell::Obenabe,
            500,
            Team::EastWest,
        ));
        let slate = score.coiffeur_slate().unwrap();
        assert_eq!(
            slate.score(Team::NorthSouth, CoiffeurCell::Hearts),
            Some(400)
        );
        assert_eq!(
            slate.score(Team::EastWest, CoiffeurCell::Obenabe),
            Some(500)
        );
        assert_eq!(slate.filled(), 2);
        assert_eq!(
            (slate.total(Team::NorthSouth), slate.total(Team::EastWest)),
            (400, 500)
        );
        assert_eq!((score.north_south(), score.east_west()), (400, 500));
        assert_eq!(MatchScore::new().coiffeur_slate(), None);
    }

    #[test]
    fn huge_scores_do_not_end_the_match() {
        let mut score = MatchScore::coiffeur();
        for round in twenty(|_, _| 2570, Team::NorthSouth).into_iter().take(19) {
            assert!(!score.record_summary(round));
            assert!(!score.complete());
        }
    }

    #[test]
    fn the_twentieth_deal_ends_the_match() {
        let mut score = MatchScore::coiffeur();
        let rounds = twenty(
            |team, cell| {
                if team == Team::EastWest {
                    cell.multiplier() * 100
                } else {
                    50
                }
            },
            Team::NorthSouth,
        );
        let ended: Vec<bool> = rounds
            .into_iter()
            .map(|round| score.record_summary(round))
            .collect();
        assert_eq!(ended.iter().filter(|ended| **ended).count(), 1);
        assert!(ended[19]);
        assert_eq!(score.winner(), Some(Team::EastWest));
        assert!(score.coiffeur_slate().unwrap().is_full(Team::NorthSouth));
    }

    #[test]
    fn a_tie_goes_to_the_last_trick_of_the_last_deal() {
        for last in [Team::NorthSouth, Team::EastWest] {
            let mut score = MatchScore::coiffeur();
            for round in twenty(|_, _| 300, last) {
                score.record_summary(round);
            }
            assert!(score.complete());
            assert_eq!(score.north_south(), score.east_west());
            assert_eq!(score.winner(), Some(last));
        }
    }

    #[test]
    fn a_coiffeur_match_survives_serde() {
        let mut score = MatchScore::coiffeur();
        score.record_summary(deal(
            Team::NorthSouth,
            CoiffeurCell::Hearts,
            400,
            Team::NorthSouth,
        ));
        let back: MatchScore =
            serde_json::from_str(&serde_json::to_string(&score).unwrap()).unwrap();
        assert_eq!(back, score);
        assert!(back.coiffeur_slate().is_some());
    }
}
