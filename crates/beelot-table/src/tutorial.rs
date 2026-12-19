//! The tutorial's course (US-199, US-257): six lessons, one idea each. A lesson is a whole round from its first trick: a
//! fixed deal, a script of every card played and the plays the coach explains, which win the round for the player's side.
//! A lesson starts in the play, with the player (seat 0) on the declaring team. Its explanations are derived from the
//! cards by `beelot_game::bot::hints::explain_card`, so a lesson holds no text.

use std::sync::{LazyLock, OnceLock};

use beelot_game::bidding::BiddingState;
use beelot_game::bidding::{AuctionDecision, AuctionView};
use beelot_game::board::PlayView;
use beelot_game::bot::BotStrategy;
use beelot_game::bot::hints::{AuctionReason, CardReason};
use beelot_game::bot::sampling::SamplingStrategy;
use beelot_game::bot::strategies;
use beelot_game::{Card, ClassicRules, Difficulty, SplitMix64, Suit, Trump, Variant};
use serde::{Deserialize, Serialize};

/// What a tutorial table plays: one of the lessons, or the free game that follows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Tutorial {
    Lesson {
        id: String,
    },
    /// A lesson on bidding (US-244): the auction from a fixed deal, then four bots play the round.
    Bidding {
        id: String,
    },
    Free,
}

/// A lesson. Seats are numbered in play order; the player is seat 0 and seat 2 is the partner. `hands` lists the four
/// hands of eight cards by seat, `script` every card played in order (from the seat after the dealer) to the end of the
/// round, and `coached` the indexes of `script` that are the player's plays to coach; the player's other plays of the
/// script are the ones that finish the round won.
#[derive(Debug)]
pub struct Lesson {
    pub id: &'static str,
    pub dealer: usize,
    pub trump: Suit,
    pub hands: [&'static str; 4],
    pub script: &'static str,
    pub coached: &'static [usize],
    /// The reason the first coached card must give: what the lesson teaches.
    pub teaches: CardReason,
}

fn cards(codes: &str) -> Vec<Card> {
    codes
        .split_whitespace()
        .map(|code| code.parse().expect("a lesson's card code"))
        .collect()
}

impl Lesson {
    pub fn hands(&self) -> [Vec<Card>; 4] {
        self.hands.map(cards)
    }

    pub fn script(&self) -> Vec<Card> {
        cards(self.script)
    }

    /// The round at its first card.
    pub fn bidding(&self) -> BiddingState {
        BiddingState::preset(
            self.dealer,
            self.hands(),
            self.trump,
            0,
            Box::new(SplitMix64::new(0)),
        )
    }

    /// Whether the play at `index` of the script is one the coach explains.
    pub fn coaches(&self, index: usize) -> bool {
        self.coached.contains(&index)
    }

    /// The bots of this lesson: they play its script.
    pub fn bot(&self) -> &'static ScriptedBot {
        let position = LESSONS
            .iter()
            .position(|lesson| lesson.id == self.id)
            .expect("a listed lesson");
        &bots()[position]
    }
}

/// Plays a lesson's script: the card whose turn it is in the play order, then, once the script has ended, what a
/// Relaxed bot would play.
#[derive(Debug)]
pub struct ScriptedBot {
    script: Vec<Card>,
}

impl BotStrategy for ScriptedBot {
    fn decide_auction(&self, view: &AuctionView) -> AuctionDecision {
        strategies::for_difficulty(Difficulty::Relaxed).decide_auction(view)
    }

    fn choose_card(&self, view: &PlayView) -> Card {
        let index = view.tricks.len() * 4 + view.current_trick.len();
        match self.script.get(index) {
            Some(card) if view.legal_cards.contains(card) => *card,
            _ => strategies::for_difficulty(Difficulty::Relaxed).choose_card(view),
        }
    }
}

fn bots() -> &'static [ScriptedBot] {
    static BOTS: OnceLock<Vec<ScriptedBot>> = OnceLock::new();
    BOTS.get_or_init(|| {
        LESSONS
            .iter()
            .map(|lesson| ScriptedBot {
                script: lesson.script(),
            })
            .collect()
    })
}

pub fn lessons() -> &'static [Lesson] {
    &LESSONS
}

pub fn lesson(id: &str) -> Option<&'static Lesson> {
    LESSONS.iter().find(|lesson| lesson.id == id)
}

static LESSONS: [Lesson; 6] = [
    Lesson {
        id: "what-is-a-trick",
        dealer: 3,
        trump: Suit::Clubs,
        hands: [
            "9D 9S AD KC QC 10C 8C 9C",
            "JS 8S 7C 7D AH 7S JD 8H",
            "10H AS KS AC JC JH 10S QD",
            "7H 8D KD QH 9H KH 10D QS",
        ],
        script: "AD 7D QD 8D 9D JD AC KD JC 7H 8C 7C AS QS 9S 7S 10S 9H QC 8S KC 8H 10H QH 10C JS JH KH",
        coached: &[0, 4],
        teaches: CardReason::CashMaster,
    },
    Lesson {
        id: "trump-and-jack",
        dealer: 3,
        trump: Suit::Clubs,
        hands: [
            "7C 8C QS 7S JC AC 10D 10H",
            "7D 9S 9C JH JD 8S 9H AH",
            "AS KS JS KC 10S QC 10C QD",
            "KH 7H QH 8H 9D KD AD 8D",
        ],
        script: "JC 9C QC 7H AC 7D KC 8H 7S 8S KS 8D AS 9D QS 9S 10S QH 10D 9H JS KH 10H JD QD KD 7C JH",
        coached: &[0, 4],
        teaches: CardReason::LeadTrumps,
    },
    Lesson {
        id: "card-points",
        dealer: 0,
        trump: Suit::Spades,
        hands: [
            "JC QC JS 10C 9S 10S 8S 8C",
            "10H 7D JD 9D 9C 8D QD KH",
            "KS AD QH 7S AC QS 7H 8H",
            "AH KC 9H AS JH 10D KD 7C",
        ],
        script: "7D AD KD 10C AC 7C QC 9C 7H AH 8S KH JS 8D 7S AS 9S 9D QS 9H 8C JD KS KC 8H JH 10S 10H",
        coached: &[3, 6],
        teaches: CardReason::GivePoints,
    },
    Lesson {
        id: "follow-suit",
        dealer: 2,
        trump: Suit::Diamonds,
        hands: [
            "AD KD AC AH 10D QD 9C 9S",
            "9H JC 7S 8D JH KS KC 7H",
            "JS 8S 9D 7C AS QS JD 10H",
            "10S QC 10C 8C 8H QH 7D KH",
        ],
        script: "8H AH 7H 10H AC JC 7C 8C 9C KC 9D QC JD 7D QD 8D AS 10S 9S 7S 8S QH KD KS 10D 9H JS KH",
        coached: &[1, 4],
        teaches: CardReason::OnlyLegalCard,
    },
    Lesson {
        id: "cut",
        dealer: 1,
        trump: Suit::Clubs,
        hands: [
            "7S AD KC 10C 9C AC JC QC",
            "JH QS 7H 9S 9H JS 10H 7C",
            "10D 8C KS QD 7D 8H 9D 10S",
            "QH 8S 8D KH AH AS KD JD",
        ],
        script: "8H AH QC 7H KC 7C 8C 8S AD 9S QD 8D 7S JS KS AS JD 10C 9H 9D AC JH 7D QH 9C QS 10D KH",
        coached: &[2, 4],
        teaches: CardReason::WinCheaply,
    },
    Lesson {
        id: "partners-trick",
        dealer: 0,
        trump: Suit::Clubs,
        hands: [
            "AC KC 8D 9C AD QC 7D JC",
            "JS 8H 9S 9D QD KS 7S JD",
            "AS QH AH 8C JH 10D QS KD",
            "10H 10C 9H 7C 8S 7H 10S KH",
        ],
        script: "7S AS 8S 8D AH 7H 7D 8H JH KH AC 9S 9C 9D 8C 7C JC JS 10D 10C AD JD KD 9H QC KS QH 10H",
        coached: &[3, 6],
        teaches: CardReason::KeepPartnersTrick,
    },
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use beelot_game::bot::hints::explain_card;

    use super::*;

    #[test]
    fn lesson_ids_are_unique_and_found() {
        let ids: HashSet<&str> = lessons().iter().map(|lesson| lesson.id).collect();
        assert_eq!(ids.len(), lessons().len());
        for lesson_ in lessons() {
            assert_eq!(lesson(lesson_.id).map(|found| found.id), Some(lesson_.id));
        }
        assert!(lesson("nope").is_none());
    }

    #[test]
    fn every_lesson_deals_the_whole_deck_once() {
        for lesson in lessons() {
            let all: Vec<Card> = lesson.hands().into_iter().flatten().collect();
            assert_eq!(all.len(), 32, "{}", lesson.id);
            let distinct: HashSet<Card> = all.iter().copied().collect();
            assert_eq!(distinct.len(), 32, "{}", lesson.id);
            assert!(
                lesson.hands().iter().all(|hand| hand.len() == 8),
                "{}",
                lesson.id
            );
        }
    }

    #[test]
    fn every_lesson_plays_to_its_end_and_teaches_its_reason() {
        for lesson in lessons() {
            let mut board = lesson.bidding().into_board().expect("a preset board");
            let script = lesson.script();
            for (index, &card) in script.iter().enumerate() {
                if board.reviewing_completed_trick() {
                    board.continue_after_trick().unwrap();
                }
                let seat = board.active_seat();
                let view = board.play_view(seat);
                assert!(
                    view.legal_cards.contains(&card),
                    "{} play {index}: {card} is not legal for seat {seat}",
                    lesson.id
                );
                let last_coached = *lesson.coached.last().unwrap();
                if lesson.coaches(index) {
                    assert_eq!(seat, 0, "{} play {index} is the player's", lesson.id);
                    let explained = explain_card(&view, card);
                    if index == lesson.coached[0] {
                        assert_eq!(explained.why, lesson.teaches, "{}", lesson.id);
                    }
                    assert_eq!(
                        explained.others.len(),
                        view.legal_cards.len() - 1,
                        "{} play {index}",
                        lesson.id
                    );
                } else if index < last_coached {
                    assert_ne!(seat, 0, "{} play {index} is a bot's", lesson.id);
                }
                board.play(seat, card, false).unwrap();
            }
        }
    }

    /// US-256: following the coach, then the script, the player's side wins every lesson's round, and the coached
    /// plays are the player's first plays, from the first trick.
    #[test]
    fn every_lesson_is_won_by_the_players_side() {
        for lesson in lessons() {
            let mut board = lesson.bidding().into_board().expect("a preset board");
            for &card in &lesson.script() {
                if board.reviewing_completed_trick() {
                    board.continue_after_trick().unwrap();
                }
                let seat = board.active_seat();
                board.play(seat, card, false).unwrap();
            }
            if board.reviewing_completed_trick() {
                board.continue_after_trick().unwrap();
            }
            let result = board.round_result().expect("the script ends the round");
            assert!(
                result.contract_made && result.north_south_awarded > result.east_west_awarded,
                "{}: the player's side does not win ({} to {})",
                lesson.id,
                result.north_south_awarded,
                result.east_west_awarded
            );
            assert!(
                lesson.coached[0] < 4,
                "{} starts coaching in the first trick",
                lesson.id
            );
        }
    }

    #[test]
    fn the_scripted_bot_plays_the_script_then_a_legal_card() {
        let lesson = lesson("what-is-a-trick").unwrap();
        let mut board = lesson.bidding().into_board().unwrap();
        // A bot whose script ends after the first trick.
        let bot = ScriptedBot {
            script: lesson.script()[..4].to_vec(),
        };
        for card in lesson.script().into_iter().take(4) {
            let seat = board.active_seat();
            let view = board.play_view(seat);
            if seat != 0 {
                assert_eq!(bot.choose_card(&view), card);
            }
            board.play(seat, card, false).unwrap();
        }
        board.continue_after_trick().unwrap();
        let view = board.play_view(board.active_seat());
        assert!(view.legal_cards.contains(&bot.choose_card(&view)));
    }
}

/// A lesson on bidding (US-244). The deal is the seeded deal of `variant`, so the same lesson always deals the same cards;
/// the player (seat 0) is coached to make, at each of their turns, the call of the lesson's strategy (`calls` lists
/// them, a test pins them); once the auction is over the bots play the round, the player's seat included.
#[derive(Debug)]
pub struct BiddingLesson {
    pub id: &'static str,
    pub variant: Variant,
    pub dealer: usize,
    pub seed: i64,
    /// The calls the coach asks for, in order.
    pub calls: &'static [AuctionDecision],
    /// The reason the coach gives for the last of them: what the lesson teaches.
    pub teaches: AuctionReason,
    /// Whether the bots' round makes the contract.
    pub contract_made: bool,
}

impl BiddingLesson {
    /// The auction at its start.
    pub fn bidding(&self) -> BiddingState {
        BiddingState::dealt_from_with_rules(
            self.variant,
            self.dealer,
            Box::new(SplitMix64::new(self.seed)),
            None,
            ClassicRules::default(),
        )
    }
}

/// The samples the bots of a bidding lesson solve per card: a fixed number and no time budget, so the lesson's round
/// is the same on every machine.
pub const BIDDING_SAMPLES: usize = 20;

/// The bots of the bidding lessons: they call, and play the whole round, the same way every time.
pub fn bidding_bot() -> &'static dyn BotStrategy {
    static BOT: LazyLock<SamplingStrategy> = LazyLock::new(|| {
        SamplingStrategy::with_settings(1, BIDDING_SAMPLES, None, 3).with_learned_bidding()
    });
    &*BOT
}

pub fn bidding_lessons() -> &'static [BiddingLesson] {
    &BIDDING_LESSONS
}

pub fn bidding_lesson(id: &str) -> Option<&'static BiddingLesson> {
    BIDDING_LESSONS.iter().find(|lesson| lesson.id == id)
}

static BIDDING_LESSONS: [BiddingLesson; 6] = [
    BiddingLesson {
        id: "take-the-card",
        variant: Variant::Classic,
        dealer: 2,
        seed: 1,
        calls: &[AuctionDecision::Trump {
            suit: Suit::Diamonds,
        }],
        teaches: AuctionReason::Take,
        contract_made: true,
    },
    BiddingLesson {
        id: "pass-weak-hand",
        variant: Variant::Classic,
        dealer: 3,
        seed: 1,
        calls: &[AuctionDecision::Pass],
        teaches: AuctionReason::PassWeak,
        contract_made: true,
    },
    BiddingLesson {
        id: "second-round",
        variant: Variant::Classic,
        dealer: 2,
        seed: 9,
        calls: &[
            AuctionDecision::Pass,
            AuctionDecision::Trump { suit: Suit::Spades },
        ],
        teaches: AuctionReason::Take,
        contract_made: true,
    },
    BiddingLesson {
        id: "how-high",
        variant: Variant::Contree,
        dealer: 3,
        seed: 21,
        calls: &[AuctionDecision::Bid {
            value: 100,
            trump: Trump::Clubs,
        }],
        teaches: AuctionReason::BidHandValue,
        contract_made: true,
    },
    BiddingLesson {
        id: "support-partner",
        variant: Variant::Contree,
        dealer: 0,
        seed: 10,
        calls: &[AuctionDecision::Bid {
            value: 100,
            trump: Trump::Spades,
        }],
        teaches: AuctionReason::SupportPartner,
        contract_made: true,
    },
    BiddingLesson {
        id: "coinche",
        variant: Variant::Contree,
        dealer: 0,
        seed: 166,
        calls: &[AuctionDecision::Coinche],
        teaches: AuctionReason::Coinche,
        contract_made: false,
    },
];
