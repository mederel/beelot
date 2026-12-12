//! The bidding lessons (US-244): their deals, the coach's calls and the round the bots play after the player's call.

use beelot_game::bidding::{AuctionDecision, AuctionView, BiddingState};
use beelot_game::bot::turns::{play_turn, take_auction_turn};
use beelot_game::{SplitMix64, Variant};

use beelot_game::bot::hints::explain_call;

use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

use crate::tutorial::{Tutorial, bidding_bot, bidding_lesson, bidding_lessons};
use crate::{Action, Actor, Refusal, Table, TableSetup};

const T0: OffsetDateTime = datetime!(2026-12-12 12:00 UTC);

fn code(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Conflict { code, .. } => code,
        other => panic!("not a conflict: {other:?}"),
    }
}

/// What a lesson's deal comes to when the bots play it, the player's seat included.
struct Rehearsal {
    /// Seat 0's turns to call, with the call the strategy makes at each.
    turns: Vec<(AuctionView, AuctionDecision)>,
    contract_made: bool,
    /// A capot ends a match whatever its target: the lessons avoid it, so that their panel is not covered.
    capot: bool,
    declarer: usize,
}

/// Plays the seeded deal: seat 0 makes the strategy's call at each of its turns, the others call as the strategy does,
/// and the round is played. `None` when the auction ends before seat 0's first turn or without a contract.
fn rehearse(variant: Variant, dealer: usize, seed: i64) -> Option<Rehearsal> {
    let bot = bidding_bot();
    let mut bidding = BiddingState::dealt_from_with_rules(
        variant,
        dealer,
        Box::new(SplitMix64::new(seed)),
        None,
        beelot_game::ClassicRules::default(),
    );
    let mut turns = Vec::new();
    while bidding.completed_board().is_none() {
        if bidding.active_seat() == 0 {
            let view = bidding.auction_view(0);
            let call = bot.decide_auction(&view);
            turns.push((view, call));
        }
        take_auction_turn(&mut bidding, bot).ok()?;
        (bidding.deals() == 1).then_some(())?;
    }
    if turns.is_empty() {
        return None;
    }
    let mut board = bidding.into_board()?;
    while board.round_result().is_none() {
        if board.reviewing_completed_trick() {
            board.continue_after_trick().ok()?;
        } else {
            play_turn(&mut board, bot).ok()?;
        }
    }
    Some(Rehearsal {
        turns,
        contract_made: board.round_result()?.contract_made,
        capot: board.round_result()?.capot_team.is_some(),
        declarer: board.declarer(),
    })
}

/// The first seeded deal that fits `wanted`, printed as the lesson's data.
fn find(name: &str, variant: Variant, wanted: impl Fn(&Rehearsal) -> bool) {
    let wanted = |r: &Rehearsal| !r.capot && wanted(r);
    for seed in 0..400 {
        for dealer in 0..4 {
            if let Some(found) = rehearse(variant, dealer, seed).filter(&wanted) {
                println!(
                    "{name}: dealer {dealer}, seed {seed}, calls {:?}, made {}, declarer {}",
                    found
                        .turns
                        .iter()
                        .map(|(_, call)| *call)
                        .collect::<Vec<_>>(),
                    found.contract_made,
                    found.declarer
                );
                return;
            }
        }
    }
    println!("{name}: none found");
}

/// Searches the deals of the lessons: `cargo test -p beelot-table --release search_bidding_lessons -- --ignored --nocapture`.
#[test]
#[ignore = "a search that prints the lessons' data"]
fn search_bidding_lessons() {
    use AuctionDecision::{Bid, Coinche, Pass, Trump};
    let last = |r: &Rehearsal| r.turns[r.turns.len() - 1].1;
    find("take-the-card", Variant::Classic, |r| {
        r.turns.len() == 1 && matches!(last(r), Trump { .. }) && r.contract_made
    });
    find("pass-weak-hand", Variant::Classic, |r| {
        r.turns.len() == 1 && last(r) == Pass && r.turns[0].0.round == 1
    });
    find("second-round", Variant::Classic, |r| {
        r.turns.len() == 2
            && r.turns[0].1 == Pass
            && matches!(last(r), Trump { .. })
            && r.turns[1].0.round == 2
            && r.contract_made
    });
    find("how-high", Variant::Contree, |r| {
        r.turns.len() == 1
            && matches!(last(r), Bid { value, .. } if value >= 90)
            && r.turns[0].0.highest_bid == 0
            && r.contract_made
    });
    find("support-partner", Variant::Contree, |r| {
        r.turns.len() == 1
            && matches!(last(r), Bid { .. })
            && r.turns[0].0.partner_holds_contract()
            && r.contract_made
    });
    find("coinche", Variant::Contree, |r| {
        r.turns.len() == 1 && last(r) == Coinche && !r.contract_made
    });
}

#[test]
fn each_lessons_deal_comes_to_what_the_lesson_says() {
    for lesson in bidding_lessons() {
        let rehearsal = rehearse(lesson.variant, lesson.dealer, lesson.seed)
            .unwrap_or_else(|| panic!("{} reaches seat 0 with a contract", lesson.id));
        let calls: Vec<_> = rehearsal.turns.iter().map(|(_, call)| *call).collect();
        assert_eq!(calls, lesson.calls, "{}: the player's calls", lesson.id);
        let (view, call) = rehearsal.turns.last().unwrap();
        assert_eq!(
            explain_call(view, *call).why,
            lesson.teaches,
            "{}: what the last call teaches",
            lesson.id
        );
        assert_eq!(
            rehearsal.contract_made, lesson.contract_made,
            "{}: the contract",
            lesson.id
        );
    }
}

fn lesson_table(id: &str) -> Table {
    Table::tutorial(
        Uuid::new_v4(),
        Tutorial::Bidding { id: id.into() },
        TableSetup::seeded(1),
        T0,
    )
    .unwrap()
}

/// The action that makes the call.
fn action_of(call: AuctionDecision) -> Action {
    match call {
        AuctionDecision::Pass => Action::Pass,
        AuctionDecision::Trump { suit } => Action::Trump { suit },
        AuctionDecision::Bid { value, trump } => Action::Contract {
            value,
            suit: Some(trump),
        },
        AuctionDecision::Coinche => Action::Coinche,
        other => panic!("{other:?} is not a call of these lessons"),
    }
}

/// Follows the coach to the end of the auction; returns the calls it asked for.
fn follow_the_coach(table: &mut Table) -> Vec<AuctionDecision> {
    let mut asked = Vec::new();
    while let Some(coach) = table.call_coach() {
        assert_eq!(coach.lesson.steps, bidding_lesson_calls(&coach.lesson.id));
        asked.push(coach.call);
        table
            .apply(Actor::Device, action_of(coach.call), T0)
            .unwrap_or_else(|refusal| panic!("{:?}: {refusal}", coach.call));
    }
    asked
}

fn bidding_lesson_calls(id: &str) -> usize {
    bidding_lesson(id).unwrap().calls.len()
}

#[test]
fn each_lesson_opens_in_the_auction_of_its_variant_at_the_players_turn() {
    for lesson in bidding_lessons() {
        let table = lesson_table(lesson.id);
        assert_eq!(table.lobby().variant(), lesson.variant, "{}", lesson.id);
        assert!(table.board().is_none(), "{}: no card yet", lesson.id);
        assert!(table.coach().is_none(), "{}: no card to coach", lesson.id);
        let coach = table.call_coach().expect("the player's turn to call");
        assert_eq!(coach.lesson.id, lesson.id);
        assert_eq!(coach.lesson.lessons, 6);
        assert_eq!(coach.call, lesson.calls[0]);
        assert!(!table.lesson_done());
    }
}

#[test]
fn a_wrong_legal_call_is_refused_with_its_own_code_and_changes_nothing() {
    for lesson in bidding_lessons() {
        let mut table = lesson_table(lesson.id);
        let coach = table.call_coach().unwrap();
        let (wrong, _) = coach.others.first().copied().expect("another legal call");
        let version = table.version();
        let refusal = table
            .apply(Actor::Device, action_of(wrong), T0)
            .expect_err("a wrong call is refused");
        assert_eq!(code(refusal), "tutorial-call", "{}", lesson.id);
        assert_eq!(table.version(), version, "{}", lesson.id);
        assert_eq!(table.call_coach().unwrap(), coach, "{}", lesson.id);
    }
}

#[test]
fn an_illegal_call_keeps_its_normal_refusal() {
    let mut table = lesson_table("how-high");
    let refusal = table
        .apply(
            Actor::Device,
            Action::Contract {
                value: 75,
                suit: Some(beelot_game::Trump::Hearts),
            },
            T0,
        )
        .unwrap_err();
    assert_ne!(code(refusal), "tutorial-call");
}

#[test]
fn following_the_coach_plays_the_round_to_the_lessons_outcome() {
    for lesson in bidding_lessons() {
        let mut table = lesson_table(lesson.id);
        let asked = follow_the_coach(&mut table);
        assert_eq!(asked, lesson.calls, "{}: the calls asked for", lesson.id);
        assert!(table.lesson_done(), "{}", lesson.id);
        let result = table.board().unwrap().round_result().unwrap();
        assert_eq!(result.contract_made, lesson.contract_made, "{}", lesson.id);
        assert!(
            !rehearse(lesson.variant, lesson.dealer, lesson.seed)
                .unwrap()
                .capot,
            "{}",
            lesson.id
        );
        assert!(
            !table.match_score().unwrap().complete(),
            "{}: the match goes on, so the lesson's panel stays",
            lesson.id
        );
    }
}

#[test]
fn nothing_is_accepted_once_the_bots_have_played_the_round() {
    let mut table = lesson_table("take-the-card");
    follow_the_coach(&mut table);
    let version = table.version();
    for action in [
        Action::Pass,
        Action::Coinche,
        Action::NextRound,
        Action::Card {
            rank: "A".into(),
            suit: beelot_game::Suit::Clubs,
            declare: None,
        },
    ] {
        assert!(table.apply(Actor::Device, action, T0).is_err());
    }
    assert_eq!(table.version(), version);
}

#[test]
fn a_bidding_lesson_replays_from_its_log() {
    let mut table = lesson_table("how-high");
    follow_the_coach(&mut table);
    let replayed = Table::replay(table.origin(), TableSetup::seeded(1), table.entries()).unwrap();
    assert!(replayed.lesson_done());
    assert_eq!(replayed.tutorial_kind(), table.tutorial_kind());
}
