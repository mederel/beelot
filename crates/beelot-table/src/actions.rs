//! What a player can do at a table: one tagged JSON object per request.

use beelot_game::coiffeur::CoiffeurChoice;
use beelot_game::{ClassicRules, KlaverjasRules, PilottaRules, SchieberRules, Suit, Trump};
use serde::{Deserialize, Serialize};

use super::reactions::TableReaction;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Action {
    Ready {
        ready: bool,
    },
    Seat {
        position: usize,
    },
    Start {
        #[serde(default)]
        fill_with_bots: bool,
    },
    Settings {
        announcements: Option<bool>,
        all_trumps: Option<bool>,
        /// The Klaverjas rule set (US-214).
        #[serde(default)]
        klaverjas_rules: Option<KlaverjasRules>,
        /// The Pilotta rule set (US-217).
        #[serde(default)]
        pilotta_rules: Option<PilottaRules>,
        /// The Schieber rule set (US-220).
        #[serde(default)]
        schieber_rules: Option<SchieberRules>,
        /// How many play a Differenzler table, three or four (US-222).
        #[serde(default)]
        differenzler_players: Option<usize>,
        /// The Classic rule options (US-225).
        #[serde(default)]
        classic_rules: Option<ClassicRules>,
        turn_timer: Option<u32>,
        target: Option<i32>,
    },
    /// Allows or forbids spectators (US-071).
    Spectators {
        allowed: bool,
    },
    /// Chooses the avatar of the player's seat, or takes it off with `null` (US-235).
    Avatar {
        avatar: Option<String>,
    },
    Pass,
    Trump {
        suit: Suit,
    },
    /// `suit` names the contract: a suit, `ALL_TRUMPS` or `NO_TRUMPS`.
    Contract {
        value: i32,
        suit: Option<Trump>,
    },
    Coinche,
    /// Differenzler: the card points the player expects to take in the deal (US-222).
    Predict {
        points: u16,
    },
    /// Bazar Blot: the bidding team answers a contra (US-216).
    Recontra,
    /// Schieber: forehand pushes the choice of the trump to their partner (US-220).
    Schieben,
    /// Schieber: names the trump suit, `NO_TRUMPS` (Obenabe) or `BOTTOM_UP` (Undenufe).
    Choose {
        trump: Trump,
    },
    /// Coiffeur: a cell of the team's slate and what is played in it (US-221), as
    /// `{"type": "chooseCoiffeur", "cell": "SLALOM", "play": {"kind": "SLALOM", "first": "TOP_DOWN"}}`.
    ChooseCoiffeur {
        #[serde(flatten)]
        choice: CoiffeurChoice,
    },
    Card {
        rank: String,
        suit: Suit,
        declare: Option<bool>,
    },
    ContinueTrick,
    /// Takes back the card just played at a solo table (US-146).
    Undo,
    NextRound,
    Rematch,
    React {
        reaction: TableReaction,
    },
    Leave,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn parse(value: serde_json::Value) -> Action {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn actions_are_tagged_by_type_with_camel_case_fields() {
        assert_eq!(
            parse(json!({"type": "ready", "ready": true})),
            Action::Ready { ready: true }
        );
        assert_eq!(
            parse(json!({"type": "start", "fillWithBots": true})),
            Action::Start {
                fill_with_bots: true
            }
        );
        assert_eq!(
            parse(json!({"type": "settings", "turnTimer": 30})),
            Action::Settings {
                announcements: None,
                all_trumps: None,
                klaverjas_rules: None,
                pilotta_rules: None,
                schieber_rules: None,
                differenzler_players: None,
                classic_rules: None,
                turn_timer: Some(30),
                target: None,
            }
        );
        assert_eq!(
            parse(json!({"type": "contract", "value": 90, "suit": "HEARTS"})),
            Action::Contract {
                value: 90,
                suit: Some(Trump::Hearts)
            }
        );
        assert_eq!(
            parse(json!({"type": "card", "rank": "10", "suit": "SPADES", "declare": true})),
            Action::Card {
                rank: "10".into(),
                suit: Suit::Spades,
                declare: Some(true)
            }
        );
        assert_eq!(
            parse(json!({"type": "continueTrick"})),
            Action::ContinueTrick
        );
        assert_eq!(parse(json!({"type": "nextRound"})), Action::NextRound);
        assert_eq!(
            parse(json!({"type": "react", "reaction": "WELL_PLAYED"})),
            Action::React {
                reaction: TableReaction::WellPlayed
            }
        );
    }

    #[test]
    fn unknown_actions_are_refused() {
        assert!(serde_json::from_value::<Action>(json!({"type": "cheat"})).is_err());
        assert!(serde_json::from_value::<Action>(json!({"type": "ready"})).is_err());
    }
}
