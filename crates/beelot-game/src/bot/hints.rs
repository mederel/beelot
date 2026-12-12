//! Hints (US-065): the card or bid the Challenging bot would choose, and a reason for it. The sampling
//! search only returns a choice, so the reason is derived afterwards from the situation.

use serde::Serialize;

use super::memory::CardMemory;
use super::rule_based::by_value;
use super::strategies;
use crate::bidding::{AuctionDecision, AuctionView};
use crate::board::PlayView;
use crate::card::{Card, Difficulty, Suit, Trump, Variant};
use crate::rules;

/// Why a card is the hint. Serialized as the code the client translates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CardReason {
    LeadTrumps,
    CashMaster,
    LeadLow,
    GivePoints,
    KeepPartnersTrick,
    WinCheaply,
    ThrowCheapest,
    BestForRound,
    /// The only card the rules allow.
    OnlyLegalCard,
}

/// The first reason that holds for the card, or `BestForRound` when none does.
pub(crate) fn card_reason(view: &PlayView, card: Card) -> CardReason {
    if view.legal_cards.len() == 1 {
        return CardReason::OnlyLegalCard;
    }
    let memory = CardMemory::new(view);
    if view.current_trick.is_empty() {
        lead_reason(view, &memory, card)
    } else {
        follow_reason(view, &memory, card)
    }
}

fn lead_reason(view: &PlayView, memory: &CardMemory, card: Card) -> CardReason {
    let by_value = by_value(view.trump);
    if view.trump.suit_contract() && view.trump.is_trump(card.suit) {
        CardReason::LeadTrumps
    } else if memory.master(card) {
        CardReason::CashMaster
    } else if !view
        .hand
        .iter()
        .any(|other| other.suit == card.suit && by_value(other, &card).is_lt())
    {
        CardReason::LeadLow
    } else {
        CardReason::BestForRound
    }
}

/// A trick in progress as the viewer sees it.
struct TrickState {
    winning: Card,
    lead: crate::card::Suit,
    partner_winning: bool,
    /// Nobody left to play can still beat the winning card.
    sure: bool,
}

impl TrickState {
    fn new(view: &PlayView, memory: &CardMemory) -> Option<Self> {
        if view.current_trick.is_empty() {
            return None;
        }
        let cards: Vec<Card> = view
            .current_trick
            .iter()
            .map(|played| played.card)
            .collect();
        let winning = view.current_trick[rules::winning_index(&cards, view.trump)];
        let lead = cards[0].suit;
        let still_to_play = 3 - view.current_trick.len();
        let sure = (1..=still_to_play)
            .map(|offset| (view.seat + offset) % 4)
            .all(|seat| !memory.may_beat(seat, winning.card, lead));
        Some(Self {
            winning: winning.card,
            lead,
            partner_winning: winning.seat == (view.seat + 2) % 4,
            sure,
        })
    }
}

fn follow_reason(view: &PlayView, memory: &CardMemory, card: Card) -> CardReason {
    let by_value = by_value(view.trump);
    let state = TrickState::new(view, memory).expect("a trick is in progress");
    let beats = |contender: Card| rules::beats(contender, state.winning, state.lead, view.trump);
    let overtakes = beats(card);

    if state.partner_winning && !overtakes {
        return if state.sure && rules::points(card, view.trump) > 0 {
            CardReason::GivePoints
        } else {
            CardReason::KeepPartnersTrick
        };
    }
    let cheaper = |other: &&Card| by_value(other, &card).is_lt();
    if overtakes {
        let cheaper_winner = view
            .legal_cards
            .iter()
            .filter(cheaper)
            .any(|&other| beats(other));
        if !cheaper_winner {
            return CardReason::WinCheaply;
        }
    } else if !view.legal_cards.iter().any(|other| cheaper(&other)) {
        return CardReason::ThrowCheapest;
    }
    CardReason::BestForRound
}

/// Why a legal card is not the coached one. Serialized as the code the client translates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WhyNot {
    /// It takes a trick the partner already wins.
    OvertakesPartner,
    /// It cannot win the trick and the coached card can.
    LosesTheTrick,
    /// It wins too, with a card worth more.
    TooStrong,
    /// It hands points to the opponents' trick.
    GivesPointsAway,
    /// It gives the partner's trick fewer points than the coached card.
    KeepsPointsFromPartner,
    /// It is worth more than the coached card and the trick does not need it: better kept for later.
    KeepForLater,
    /// Both lead trumps, and the coached trump is the stronger one.
    StrongerTrumpFirst,
    /// A trump to keep: the coached card leads a plain suit instead.
    KeepTrumpsBack,
    /// It is a master too, but the coached one may as well go first.
    AlsoAMaster,
    /// The coached card leads trumps and this one does not.
    TrumpFirst,
    /// The coached card is a master to cash first.
    CashMasterFirst,
    /// Nothing simpler holds: the search finds it weaker for the round.
    WeakerForTheRound,
}

/// The coached card, why it is right, and why each other legal card is not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardExplanation {
    pub card: Card,
    pub why: CardReason,
    /// Every other legal card once, in the order of the view's legal cards.
    pub others: Vec<(Card, WhyNot)>,
}

/// Explains why `best`, one of the view's legal cards, is the card to play. It searches nothing: the caller chooses
/// `best` (the hint's card, or a lesson's).
pub fn explain_card(view: &PlayView, best: Card) -> CardExplanation {
    let memory = CardMemory::new(view);
    let state = TrickState::new(view, &memory);
    let why = card_reason(view, best);
    let others = view
        .legal_cards
        .iter()
        .copied()
        .filter(|&card| card != best)
        .map(|card| {
            (
                card,
                why_not(view, &memory, state.as_ref(), why, best, card),
            )
        })
        .collect();
    CardExplanation {
        card: best,
        why,
        others,
    }
}

fn why_not(
    view: &PlayView,
    memory: &CardMemory,
    state: Option<&TrickState>,
    why: CardReason,
    best: Card,
    card: Card,
) -> WhyNot {
    let by_value = by_value(view.trump);
    let points = |card: Card| rules::points(card, view.trump);
    match state {
        Some(state) => {
            let beats =
                |contender: Card| rules::beats(contender, state.winning, state.lead, view.trump);
            if state.partner_winning && beats(card) {
                return WhyNot::OvertakesPartner;
            }
            if !state.partner_winning && beats(best) && !beats(card) {
                return WhyNot::LosesTheTrick;
            }
            if beats(card) && beats(best) && by_value(&card, &best).is_gt() {
                return WhyNot::TooStrong;
            }
            let safe = state.partner_winning && state.sure;
            if !safe && points(card) > points(best) {
                return WhyNot::GivesPointsAway;
            }
            if safe && points(card) < points(best) {
                return WhyNot::KeepsPointsFromPartner;
            }
            if by_value(&card, &best).is_gt() {
                return WhyNot::KeepForLater;
            }
        }
        None => {
            let leads_trumps =
                |card: Card| view.trump.suit_contract() && view.trump.is_trump(card.suit);
            if leads_trumps(best) && !leads_trumps(card) {
                return WhyNot::TrumpFirst;
            }
            if why == CardReason::CashMaster {
                return if memory.master(card) {
                    WhyNot::AlsoAMaster
                } else {
                    WhyNot::CashMasterFirst
                };
            }
            if leads_trumps(best)
                && leads_trumps(card)
                && rules::strength(best, view.trump) > rules::strength(card, view.trump)
            {
                return WhyNot::StrongerTrumpFirst;
            }
            if leads_trumps(card) && !leads_trumps(best) {
                return WhyNot::KeepTrumpsBack;
            }
            if by_value(&card, &best).is_gt() {
                return WhyNot::KeepForLater;
            }
        }
    }
    WhyNot::WeakerForTheRound
}

/// Why a bid or pass is the hint. Serialized as the code the client translates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuctionReason {
    Take,
    SupportPartner,
    BidHandValue,
    Coinche,
    PassWeak,
}

pub(crate) fn auction_reason(view: &AuctionView, decision: &AuctionDecision) -> AuctionReason {
    match decision {
        AuctionDecision::Trump { .. }
        | AuctionDecision::Choose { .. }
        | AuctionDecision::ChooseCoiffeur { .. }
        // Differenzler offers no hints (`Variant::has_hints`).
        | AuctionDecision::Predict { .. } => AuctionReason::Take,
        AuctionDecision::Bid { trump, .. }
            if view.partner_holds_contract() && Some(*trump) == view.highest_bid_suit =>
        {
            AuctionReason::SupportPartner
        }
        AuctionDecision::Bid { .. } => AuctionReason::BidHandValue,
        AuctionDecision::Coinche | AuctionDecision::Recontra => AuctionReason::Coinche,
        AuctionDecision::Pass => AuctionReason::PassWeak,
    }
}

/// Why a call is not the one to make (US-244). Serialized as the code the client translates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WhyNotCall {
    /// The hand does not justify taking or bidding.
    TooWeak,
    /// The hand is strong enough to act: passing gives the contract away.
    HandIsStrongEnough,
    /// Another suit suits the hand better.
    NotYourBestSuit,
    /// The partner already holds the contract: the call would take it from them.
    OverbidsPartner,
    /// The bid is higher than the hand is worth.
    TooHigh,
    /// The bid is lower than the hand is worth.
    TooLow,
    /// The contract is not beaten by the hand: a coinche would cost more than it earns.
    NoNeedToCoinche,
    /// The opponents' bid is more than their cards can win: the call to make is the coinche.
    CoincheInstead,
    /// The partner holds the contract and the hand backs it: the call to make is to raise it, not to pass.
    BackYourPartner,
}

/// The call to make, why it is right and why each other legal call is not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallExplanation {
    pub decision: AuctionDecision,
    pub why: AuctionReason,
    pub others: Vec<(AuctionDecision, WhyNotCall)>,
}

/// The calls a seat may make in Classic Belote (take the upturned suit, or another suit in the second round) and in
/// Contrée (a higher bid in a suit, a coinche when allowed); pass is always one.
pub fn legal_calls(view: &AuctionView) -> Vec<AuctionDecision> {
    let mut calls = vec![AuctionDecision::Pass];
    match view.variant {
        Variant::Classic => {
            if let Some(upturned) = view.upturned_card {
                calls.extend(
                    Suit::ALL
                        .into_iter()
                        .filter(|&suit| (suit == upturned.suit) == (view.round == 1))
                        .map(|suit| AuctionDecision::Trump { suit }),
                );
            }
        }
        Variant::Contree => {
            for value in (80..=160).step_by(10).filter(|&v| v > view.highest_bid) {
                calls.extend(Suit::ALL.into_iter().map(|suit| AuctionDecision::Bid {
                    value,
                    trump: suit.into(),
                }));
            }
            if view.coinche_allowed {
                calls.push(AuctionDecision::Coinche);
            }
        }
        _ => {}
    }
    calls
}

fn call_suit(call: &AuctionDecision) -> Option<Trump> {
    match call {
        AuctionDecision::Bid { trump, .. } => Some(*trump),
        AuctionDecision::Trump { suit } => Some((*suit).into()),
        _ => None,
    }
}

fn call_value(call: &AuctionDecision) -> i32 {
    match call {
        AuctionDecision::Bid { value, .. } => *value,
        _ => 0,
    }
}

/// Explains why `best`, one of the view's legal calls, is the call to make. It searches nothing: the caller chooses
/// `best` (a lesson's call).
pub fn explain_call(view: &AuctionView, best: AuctionDecision) -> CallExplanation {
    let others = legal_calls(view)
        .into_iter()
        .filter(|call| *call != best)
        .map(|call| (call, why_not_call(view, best, call)))
        .collect();
    CallExplanation {
        decision: best,
        why: auction_reason(view, &best),
        others,
    }
}

fn why_not_call(view: &AuctionView, best: AuctionDecision, call: AuctionDecision) -> WhyNotCall {
    if best == AuctionDecision::Coinche {
        return WhyNotCall::CoincheInstead;
    }
    if call == AuctionDecision::Coinche {
        return WhyNotCall::NoNeedToCoinche;
    }
    if call == AuctionDecision::Pass {
        return if view.partner_holds_contract() {
            WhyNotCall::BackYourPartner
        } else {
            WhyNotCall::HandIsStrongEnough
        };
    }
    if best == AuctionDecision::Pass {
        return WhyNotCall::TooWeak;
    }
    if view.partner_holds_contract() && call_suit(&call) != view.highest_bid_suit {
        return WhyNotCall::OverbidsPartner;
    }
    if call_suit(&call) != call_suit(&best) {
        return WhyNotCall::NotYourBestSuit;
    }
    if call_value(&call) > call_value(&best) {
        WhyNotCall::TooHigh
    } else {
        WhyNotCall::TooLow
    }
}

/// The card the Challenging bot would play from this view, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardHint {
    pub card: Card,
    pub reason: CardReason,
}

/// The call the Challenging bot would make from this view, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AuctionHint {
    pub decision: AuctionDecision,
    pub reason: AuctionReason,
}

pub fn card_hint(view: &PlayView) -> CardHint {
    let card = strategies::for_difficulty(Difficulty::Challenging).choose_card(view);
    CardHint {
        card,
        reason: card_reason(view, card),
    }
}

pub fn auction_hint(view: &AuctionView) -> AuctionHint {
    let decision = strategies::for_difficulty(Difficulty::Challenging).decide_auction(view);
    AuctionHint {
        decision,
        reason: auction_reason(view, &decision),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bidding::BiddingState;
    use crate::board::{GameBoard, SeatCard};
    use crate::bot::turns::{play_turn, take_auction_turn};
    use crate::card::{Direction, Seat, Suit, Trump, Variant};
    use crate::rng::SplitMix64;

    fn card(code: &str) -> Card {
        code.parse().unwrap()
    }

    fn cards(codes: &str) -> Vec<Card> {
        codes.split_whitespace().map(card).collect()
    }

    /// The viewer sits at seat 0. `trick` lists the seat and card of each card already played.
    fn play_view(variant: Variant, trump: Trump, hand: &str, trick: &[(Seat, &str)]) -> PlayView {
        let hand = cards(hand);
        let current_trick: Vec<SeatCard> = trick
            .iter()
            .map(|&(seat, code)| SeatCard {
                seat,
                card: card(code),
            })
            .collect();
        let played: Vec<Card> = current_trick.iter().map(|played| played.card).collect();
        PlayView {
            seat: 0,
            legal_cards: rules::legal_cards(&hand, &played, trump),
            hand,
            trump,
            variant,
            contract_value: 0,
            coinched: false,
            declaring_seat: 0,
            tricks: Vec::new(),
            current_trick,
            announcements: false,
            revealed_announcements: Vec::new(),
            players: 4,
            predictions: Vec::new(),
            direction: Direction::Clockwise,
            auction: Vec::new(),
        }
    }

    fn classic(hand: &str, trick: &[(Seat, &str)]) -> PlayView {
        play_view(Variant::Classic, Trump::Hearts, hand, trick)
    }

    #[test]
    fn leading_a_trump_leads_trumps() {
        let view = classic("JH 7C 8D", &[]);
        assert_eq!(card_reason(&view, card("JH")), CardReason::LeadTrumps);
    }

    #[test]
    fn leading_the_master_of_a_plain_suit_cashes_it() {
        let view = classic("AS 7C 8D", &[]);
        assert_eq!(card_reason(&view, card("AS")), CardReason::CashMaster);
    }

    #[test]
    fn leading_the_lowest_card_of_a_suit_leads_low() {
        let view = classic("7D KD 8C", &[]);
        assert_eq!(card_reason(&view, card("7D")), CardReason::LeadLow);
    }

    #[test]
    fn following_a_sure_trick_of_the_partner_gives_points() {
        let view = classic("10S 8S 7C", &[(2, "AS"), (3, "7S")]);
        assert_eq!(card_reason(&view, card("10S")), CardReason::GivePoints);
    }

    #[test]
    fn following_a_partner_who_may_be_beaten_keeps_the_trick() {
        let view = classic("7S 8S 7C", &[(2, "10S"), (3, "9S")]);
        assert_eq!(
            card_reason(&view, card("7S")),
            CardReason::KeepPartnersTrick
        );
    }

    #[test]
    fn winning_with_the_cheapest_winner_wins_cheaply() {
        let view = classic("KS AS 7C", &[(3, "9S")]);
        assert_eq!(card_reason(&view, card("KS")), CardReason::WinCheaply);
    }

    #[test]
    fn discarding_the_cheapest_card_throws_it() {
        let view = classic("8S 9S", &[(3, "AS")]);
        assert_eq!(card_reason(&view, card("8S")), CardReason::ThrowCheapest);
    }

    #[test]
    fn a_dearer_winner_than_necessary_falls_back() {
        let view = classic("10S QS 7C", &[(3, "9S")]);
        assert_eq!(card_reason(&view, card("10S")), CardReason::BestForRound);
    }

    #[test]
    fn a_forced_card_is_the_only_legal_card() {
        let view = classic("7S 8D", &[(3, "AS")]);
        assert_eq!(view.legal_cards, cards("7S"));
        assert_eq!(card_reason(&view, card("7S")), CardReason::OnlyLegalCard);
    }

    #[test]
    fn no_suit_is_trump_under_sans_atout_or_tout_atout() {
        let no_trumps = play_view(Variant::Contree, Trump::NoTrumps, "AH 7C", &[]);
        assert_eq!(card_reason(&no_trumps, card("AH")), CardReason::CashMaster);

        let all_trumps = play_view(Variant::Contree, Trump::AllTrumps, "JH 7C", &[]);
        assert_eq!(card_reason(&all_trumps, card("JH")), CardReason::CashMaster);
    }

    fn auction_view(variant: Variant, partner_holds: Option<Trump>) -> AuctionView {
        AuctionView {
            seat: 1,
            hand: cards("JS 9S AS 10S AH AC 7D 8D"),
            upturned_card: (variant == Variant::Classic).then(|| card("7H")),
            round: 1,
            variant,
            dealer_index: 0,
            auction: Vec::new(),
            highest_bid: partner_holds.map_or(0, |_| 80),
            highest_bid_suit: partner_holds,
            highest_bidder_seat: partner_holds.map(|_| 3),
            coinche_allowed: false,
            recontra_allowed: false,
            doublings: 0,
            announcements: false,
            all_trumps: true,
            pushed: false,
            schieber_rules: Default::default(),
            coiffeur_open: Vec::new(),
            players: 4,
            predictions: Vec::new(),
            forced_take: false,
        }
    }

    #[test]
    fn choosing_a_trump_takes() {
        let first_round = auction_view(Variant::Classic, None);
        let take = AuctionDecision::Trump { suit: Suit::Hearts };
        assert_eq!(auction_reason(&first_round, &take), AuctionReason::Take);

        let second_round = AuctionView {
            round: 2,
            ..auction_view(Variant::Classic, None)
        };
        let other = AuctionDecision::Trump { suit: Suit::Spades };
        assert_eq!(auction_reason(&second_round, &other), AuctionReason::Take);
    }

    #[test]
    fn bidding_the_trump_the_partner_holds_supports_them() {
        let view = auction_view(Variant::Contree, Some(Trump::Hearts));
        let bid = AuctionDecision::Bid {
            value: 90,
            trump: Trump::Hearts,
        };
        assert_eq!(auction_reason(&view, &bid), AuctionReason::SupportPartner);
    }

    #[test]
    fn any_other_bid_is_worth_the_hand() {
        let spades = AuctionDecision::Bid {
            value: 90,
            trump: Trump::Spades,
        };
        let over_partner = auction_view(Variant::Contree, Some(Trump::Hearts));
        assert_eq!(
            auction_reason(&over_partner, &spades),
            AuctionReason::BidHandValue
        );
        let opening = auction_view(Variant::Contree, None);
        assert_eq!(
            auction_reason(&opening, &spades),
            AuctionReason::BidHandValue
        );
    }

    #[test]
    fn coinching_coinches() {
        let view = auction_view(Variant::Contree, None);
        assert_eq!(
            auction_reason(&view, &AuctionDecision::Coinche),
            AuctionReason::Coinche
        );
    }

    #[test]
    fn passing_passes_weak() {
        let view = auction_view(Variant::Contree, None);
        assert_eq!(
            auction_reason(&view, &AuctionDecision::Pass),
            AuctionReason::PassWeak
        );
    }

    fn dealt_board(seed: i64) -> GameBoard {
        let relaxed = strategies::for_difficulty(Difficulty::Relaxed);
        let mut bidding = BiddingState::new(Variant::Contree, 3, Box::new(SplitMix64::new(seed)));
        while bidding.completed_board().is_none() {
            take_auction_turn(&mut bidding, relaxed).unwrap();
        }
        bidding.into_board().unwrap()
    }

    #[test]
    fn a_card_hint_is_a_legal_card() {
        let relaxed = strategies::for_difficulty(Difficulty::Relaxed);
        let mut board = dealt_board(7);
        // The search starts at the third trick, so hint a few plays from there.
        for turn in 0..32 {
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
            }
            if board.round_result().is_some() {
                break;
            }
            let view = board.play_view(board.active_seat());
            if (12..16).contains(&turn) {
                let hint = card_hint(&view);
                assert!(
                    view.legal_cards.contains(&hint.card),
                    "turn {turn}: {hint:?}"
                );
            }
            play_turn(&mut board, relaxed).unwrap();
        }
    }

    #[test]
    fn an_auction_hint_is_a_legal_call() {
        for variant in [Variant::Contree, Variant::Classic] {
            for seed in 0..10 {
                let mut bidding = BiddingState::new(variant, 3, Box::new(SplitMix64::new(seed)));
                let seat = bidding.active_seat();
                let hint = auction_hint(&bidding.auction_view(seat));
                assert_eq!(
                    bidding.apply(seat, hint.decision),
                    Ok(()),
                    "{variant:?} {seed}"
                );
            }
        }
    }

    #[test]
    fn a_forced_card_is_the_hint() {
        let view = classic("7S 8D", &[(3, "AS")]);
        assert_eq!(
            card_hint(&view),
            CardHint {
                card: card("7S"),
                reason: CardReason::OnlyLegalCard
            }
        );
    }
    #[test]
    fn overtaking_the_partners_winning_card_is_overtakes_partner() {
        let view = classic("AC 9C", &[(1, "7C"), (2, "KC")]);
        let explained = explain_card(&view, card("9C"));
        assert_eq!(
            explained.others,
            vec![(card("AC"), WhyNot::OvertakesPartner)]
        );
    }

    #[test]
    fn a_card_that_cannot_win_when_another_can_loses_the_trick() {
        let view = classic("AD 7D", &[(1, "10D")]);
        let explained = explain_card(&view, card("AD"));
        assert_eq!(explained.others, vec![(card("7D"), WhyNot::LosesTheTrick)]);
    }

    #[test]
    fn a_dearer_winner_than_needed_is_too_strong() {
        let view = classic("10D AD", &[(1, "7D")]);
        let explained = explain_card(&view, card("10D"));
        assert_eq!(explained.why, CardReason::WinCheaply);
        assert_eq!(explained.others, vec![(card("AD"), WhyNot::TooStrong)]);
    }

    #[test]
    fn points_given_to_the_opponents_are_gives_points_away() {
        let view = classic("10C 7C", &[(1, "AC")]);
        let explained = explain_card(&view, card("7C"));
        assert_eq!(
            explained.others,
            vec![(card("10C"), WhyNot::GivesPointsAway)]
        );
    }

    #[test]
    fn a_plain_card_when_the_best_leads_trumps_is_trump_first() {
        let view = classic("JH 7C", &[]);
        let explained = explain_card(&view, card("JH"));
        assert_eq!(explained.why, CardReason::LeadTrumps);
        assert_eq!(explained.others, vec![(card("7C"), WhyNot::TrumpFirst)]);
    }

    #[test]
    fn nothing_simpler_is_weaker_for_the_round() {
        let view = classic("8C 7C", &[]);
        let explained = explain_card(&view, card("8C"));
        assert_eq!(
            explained.others,
            vec![(card("7C"), WhyNot::WeakerForTheRound)]
        );
    }

    #[test]
    fn a_dearer_card_that_changes_nothing_is_kept_for_later() {
        let view = classic("7C 8C", &[]);
        let explained = explain_card(&view, card("7C"));
        assert_eq!(explained.others, vec![(card("8C"), WhyNot::KeepForLater)]);
    }

    /// Plays whole rounds and explains the rule-based bot's card (the free tutorial's coach) at each turn from the third
    /// trick on.
    fn explained_turns(seeds: std::ops::Range<i64>) -> Vec<(PlayView, CardExplanation)> {
        let relaxed = strategies::for_difficulty(Difficulty::Relaxed);
        let mut turns = Vec::new();
        for seed in seeds {
            let mut board = dealt_board(seed);
            for turn in 0..32 {
                if board.reviewing_completed_trick() {
                    board.continue_after_trick().unwrap();
                }
                if board.round_result().is_some() {
                    break;
                }
                let view = board.play_view(board.active_seat());
                if turn >= 12 {
                    let best = relaxed.choose_card(&view);
                    turns.push((view.clone(), explain_card(&view, best)));
                }
                play_turn(&mut board, relaxed).unwrap();
            }
        }
        turns
    }

    #[test]
    fn every_other_legal_card_is_explained_once() {
        for (view, explained) in explained_turns(0..4) {
            let mut others: Vec<Card> = explained.others.iter().map(|(card, _)| *card).collect();
            let mut expected: Vec<Card> = view
                .legal_cards
                .iter()
                .copied()
                .filter(|&card| card != explained.card)
                .collect();
            others.sort_by_key(|card| card.to_string());
            expected.sort_by_key(|card| card.to_string());
            assert_eq!(others, expected);
        }
    }

    #[test]
    fn the_fallbacks_are_rare() {
        let turns = explained_turns(0..6);
        let reasons: Vec<bool> = turns
            .iter()
            .flat_map(|(_, explained)| {
                std::iter::once(explained.why == CardReason::BestForRound).chain(
                    explained
                        .others
                        .iter()
                        .map(|(_, why_not)| *why_not == WhyNot::WeakerForTheRound),
                )
            })
            .collect();
        let fallbacks = reasons.iter().filter(|&&fallback| fallback).count();
        assert!(
            fallbacks * 10 <= reasons.len(),
            "{fallbacks} of {} explanations are fallbacks",
            reasons.len()
        );
    }

    /// The auction of a seeded deal at seat 0's first turn, the others calling as a Relaxed bot does.
    fn first_turn(variant: Variant, seed: i64) -> Option<BiddingState> {
        let mut bidding =
            BiddingState::new(variant, seed as usize % 4, Box::new(SplitMix64::new(seed)));
        while bidding.active_seat() != 0 {
            let seat = bidding.active_seat();
            let view = bidding.auction_view(seat);
            let decision = strategies::for_difficulty(Difficulty::Relaxed).decide_auction(&view);
            bidding.apply(seat, decision).ok()?;
        }
        bidding.completed_board().is_none().then_some(bidding)
    }

    #[test]
    fn every_legal_call_but_the_best_is_explained_once() {
        for variant in [Variant::Classic, Variant::Contree] {
            let mut tried = 0;
            for seed in 0..40 {
                let Some(bidding) = first_turn(variant, seed) else {
                    continue;
                };
                tried += 1;
                let view = bidding.auction_view(0);
                let calls = legal_calls(&view);
                let hint = auction_hint(&view);
                assert!(
                    calls.contains(&hint.decision),
                    "{:?} is legal",
                    hint.decision
                );
                let explained = explain_call(&view, hint.decision);
                assert_eq!(explained.others.len() + 1, calls.len());
                assert!(
                    explained
                        .others
                        .iter()
                        .all(|(call, _)| *call != hint.decision)
                );
                assert_eq!(explained.why, hint.reason);
            }
            assert!(
                tried >= 10,
                "{variant:?}: only {tried} auctions reach seat 0"
            );
        }
    }

    #[test]
    fn the_auction_accepts_every_legal_call() {
        for variant in [Variant::Classic, Variant::Contree] {
            for seed in 0..10 {
                let Some(first) = first_turn(variant, seed) else {
                    continue;
                };
                for call in legal_calls(&first.auction_view(0)) {
                    let mut bidding = first_turn(variant, seed).unwrap();
                    assert_eq!(bidding.apply(0, call), Ok(()), "{call:?} at seed {seed}");
                }
            }
        }
    }

    #[test]
    fn why_not_follows_the_difference_with_the_best_call() {
        let view = auction_view(Variant::Contree, None);
        let best = AuctionDecision::Bid {
            value: 90,
            trump: Trump::Hearts,
        };
        let why = |call| why_not_call(&view, best, call);
        assert_eq!(why(AuctionDecision::Pass), WhyNotCall::HandIsStrongEnough);
        assert_eq!(why(AuctionDecision::Coinche), WhyNotCall::NoNeedToCoinche);
        assert_eq!(
            why(AuctionDecision::Bid {
                value: 120,
                trump: Trump::Hearts
            }),
            WhyNotCall::TooHigh
        );
        assert_eq!(
            why(AuctionDecision::Bid {
                value: 80,
                trump: Trump::Hearts
            }),
            WhyNotCall::TooLow
        );
        assert_eq!(
            why(AuctionDecision::Bid {
                value: 90,
                trump: Trump::Spades
            }),
            WhyNotCall::NotYourBestSuit
        );
        assert_eq!(
            why_not_call(
                &view,
                AuctionDecision::Pass,
                AuctionDecision::Bid {
                    value: 80,
                    trump: Trump::Hearts
                }
            ),
            WhyNotCall::TooWeak
        );
    }

    #[test]
    fn why_not_names_the_coinche_and_the_partner_when_they_are_the_point() {
        let view = auction_view(Variant::Contree, None);
        let bid = AuctionDecision::Bid {
            value: 90,
            trump: Trump::Hearts,
        };
        for call in [AuctionDecision::Pass, bid] {
            assert_eq!(
                why_not_call(&view, AuctionDecision::Coinche, call),
                WhyNotCall::CoincheInstead
            );
        }
        let partner = auction_view(Variant::Contree, Some(Trump::Hearts));
        let raise = AuctionDecision::Bid {
            value: 100,
            trump: Trump::Hearts,
        };
        assert_eq!(
            why_not_call(&partner, raise, AuctionDecision::Pass),
            WhyNotCall::BackYourPartner
        );
        assert_eq!(
            why_not_call(&partner, raise, AuctionDecision::Coinche),
            WhyNotCall::NoNeedToCoinche
        );
    }
}
