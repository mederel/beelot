//! Team scores added up over the rounds of a match. The first team to reach the match target
//! (1,000 points in Classic Belote and 2,000 in Contrée unless the players chose another of
//! [`TARGETS`]) wins; when both teams reach it
//! in the same round, the higher score wins, and an exact tie is settled by playing another
//! round. The rounds are kept with their contracts.

use serde::{Deserialize, Serialize};

use crate::announcements::AnnouncementKind;
use crate::card::{SchieberRules, Team, Variant};
use crate::coiffeur::CoiffeurSlate;
use crate::differenzler::{self, Standing};
use crate::scoring::{RoundResult, RoundSummary};

/// The points a Classic Belote match is played to when the players choose nothing else.
pub const DEFAULT_TARGET: i32 = 1_000;
/// The points a Contrée match is played to when the players choose nothing else (US-130).
pub const CONTREE_DEFAULT_TARGET: i32 = 2_000;
/// The points a Klaberjass match is played to when the players choose nothing else (US-219).
pub const KLABERJASS_DEFAULT_TARGET: i32 = 500;
/// The match targets players may choose (US-062).
/// Klaverjas clubs play sixteen deals or to 1,500 points (US-213).
pub const KLAVERJAS_DEFAULT_TARGET: i32 = 1_500;
pub const TARGETS: [i32; 4] = [500, 1_000, 1_500, 2_000];
/// Bazar Blot is scored in tens ("sai") and played to one of these, 301 unless the players choose another (US-216).
pub const BAZAR_BLOT_TARGETS: [i32; 4] = [101, 151, 201, 301];
pub const BAZAR_BLOT_DEFAULT_TARGET: i32 = 301;
/// Pilotta is scored in tens and played to one of these, 351 unless the players choose another (US-217).
pub const PILOTTA_TARGETS: [i32; 7] = [101, 151, 201, 251, 301, 351, 401];
pub const PILOTTA_DEFAULT_TARGET: i32 = 351;
/// Schieber with multipliers (US-220): 1500, 2500 or 3000.
pub const SCHIEBER_TARGETS: [i32; 3] = [1_500, 2_500, 3_000];
pub const SCHIEBER_DEFAULT_TARGET: i32 = 2_500;
/// Schieber without multipliers: 1000 or 1500.
pub const SCHIEBER_SINGLE_TARGETS: [i32; 2] = [1_000, 1_500];
pub const SCHIEBER_SINGLE_DEFAULT_TARGET: i32 = 1_000;

/// A Coiffeur match is twenty deals, the ten cells of both teams' slates (US-221); it has no target.
pub const COIFFEUR_DEALS: usize = 20;

/// The match targets players may choose for `variant`.
pub fn targets(variant: Variant) -> &'static [i32] {
    match variant {
        Variant::BazarBlot => &BAZAR_BLOT_TARGETS,
        Variant::Pilotta => &PILOTTA_TARGETS,
        Variant::Schieber => &SCHIEBER_TARGETS,
        Variant::Coiffeur | Variant::Differenzler => &[],
        _ => &TARGETS,
    }
}

/// The match targets players may choose for `variant` under a Schieber rule set: Schieber's depend on whether the
/// contracts multiply (US-220), the other variants' are [`targets`].
pub fn targets_for(variant: Variant, schieber: SchieberRules) -> &'static [i32] {
    match variant {
        Variant::Schieber if !schieber.multipliers => &SCHIEBER_SINGLE_TARGETS,
        _ => targets(variant),
    }
}

/// [`default_target`] under a Schieber rule set: 2500 with multipliers, 1000 without.
pub fn default_target_for(variant: Variant, schieber: SchieberRules) -> i32 {
    match variant {
        Variant::Schieber if !schieber.multipliers => SCHIEBER_SINGLE_DEFAULT_TARGET,
        _ => default_target(variant),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchScore {
    rounds: Vec<RoundSummary>,
    north_south: i32,
    east_west: i32,
    complete: bool,
    target: i32,
    /// Pilotta (US-217): the team whose reverse capot ended the match, whatever the score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    won_by_capot: Option<Team>,
    /// Schieber (US-220): the team the Stöck–Weis–Stich order gave the match to, whatever the totals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    decided_winner: Option<Team>,
    /// Coiffeur (US-221): the match ends after twenty deals, whatever the totals, and its rounds fill the slates.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    coiffeur: bool,
    /// Differenzler (US-222): the number of players of an individual match, which the rounds score seat by seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    individual: Option<usize>,
}

/// What a finished match looks back on: how many rounds it took, the biggest round, and the
/// announcements that scored (US-093).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchRecap {
    pub rounds: usize,
    /// None for a match with no round.
    pub biggest_round: Option<BiggestRound>,
    pub announcements: TeamAnnouncements,
}

/// The largest points total awarded to one team in one round; `round` counts from 1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BiggestRound {
    pub round: usize,
    pub team: Team,
    pub points: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamAnnouncements {
    pub north_south: AnnouncementCounts,
    pub east_west: AnnouncementCounts,
}

/// How many announcements of each kind a team scored over the match.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnnouncementCounts {
    pub tierce: u32,
    pub cinquante: u32,
    pub cent: u32,
    pub carre: u32,
}

impl AnnouncementCounts {
    fn add(&mut self, kind: AnnouncementKind) {
        let count = match kind {
            AnnouncementKind::Tierce => &mut self.tierce,
            AnnouncementKind::Cinquante => &mut self.cinquante,
            AnnouncementKind::Cent => &mut self.cent,
            AnnouncementKind::Carre => &mut self.carre,
        };
        *count += 1;
    }
}

/// The points a match of `variant` is played to when the players choose nothing else.
pub fn default_target(variant: Variant) -> i32 {
    match variant {
        Variant::Classic | Variant::Bela => DEFAULT_TARGET,
        Variant::Contree => CONTREE_DEFAULT_TARGET,
        Variant::Bulgarian => DEFAULT_TARGET,
        Variant::Klaberjass => KLABERJASS_DEFAULT_TARGET,
        Variant::Klaverjas => KLAVERJAS_DEFAULT_TARGET,
        Variant::BazarBlot => BAZAR_BLOT_DEFAULT_TARGET,
        Variant::Pilotta => PILOTTA_DEFAULT_TARGET,
        Variant::Schieber => SCHIEBER_DEFAULT_TARGET,
        // Coiffeur has no target: its match ends after twenty deals (US-221).
        Variant::Coiffeur | Variant::Differenzler => 0,
    }
}

impl Default for MatchScore {
    fn default() -> Self {
        Self::new()
    }
}

impl MatchScore {
    /// A match to 1,000 points.
    pub fn new() -> Self {
        Self::to(DEFAULT_TARGET).expect("1,000 is a match target")
    }

    /// A match to the default target of `variant`.
    pub fn for_variant(variant: Variant) -> Self {
        if variant == Variant::Coiffeur {
            return Self::coiffeur();
        }
        if variant == Variant::Differenzler {
            return Self::differenzler(variant.seat_count());
        }
        Self::to(default_target(variant)).expect("a default target is a match target")
    }

    /// A Coiffeur match (US-221): twenty deals and no target.
    pub fn coiffeur() -> Self {
        Self {
            won_by_capot: None,
            rounds: Vec::new(),
            north_south: 0,
            east_west: 0,
            complete: false,
            target: 0,
            decided_winner: None,
            coiffeur: true,
            individual: None,
        }
    }

    /// A Differenzler match (US-222) of three or four players: twelve deals, no target and no team.
    pub fn differenzler(players: usize) -> Self {
        Self {
            coiffeur: false,
            individual: Some(players),
            ..Self::coiffeur()
        }
    }

    /// Differenzler: the seats in place order after the deals played; `None` in a team match.
    pub fn standings(&self) -> Option<Vec<Standing>> {
        self.individual.map(|players| {
            let rounds: Vec<_> = self
                .rounds
                .iter()
                .filter_map(|round| round.differenzler.as_ref())
                .collect();
            differenzler::standings(&rounds, players)
        })
    }

    /// Coiffeur: both teams' slates as the rounds filled them; `None` in the other variants.
    pub fn coiffeur_slate(&self) -> Option<CoiffeurSlate> {
        self.coiffeur.then(|| {
            let mut slate = CoiffeurSlate::default();
            for round in &self.rounds {
                if let Some(choice) = round.coiffeur {
                    let award = match round.declaring_team {
                        Team::NorthSouth => round.result.north_south_awarded,
                        Team::EastWest => round.result.east_west_awarded,
                    };
                    slate.fill(round.declaring_team, choice.cell, award);
                }
            }
            slate
        })
    }

    /// A match to `target`, which must be one of [`TARGETS`], [`BAZAR_BLOT_TARGETS`] or [`PILOTTA_TARGETS`].
    pub fn to(target: i32) -> Option<Self> {
        let offered = TARGETS.contains(&target)
            || BAZAR_BLOT_TARGETS.contains(&target)
            || PILOTTA_TARGETS.contains(&target)
            || SCHIEBER_TARGETS.contains(&target);
        offered.then(|| Self {
            won_by_capot: None,
            rounds: Vec::new(),
            north_south: 0,
            east_west: 0,
            complete: false,
            target,
            decided_winner: None,
            coiffeur: false,
            individual: None,
        })
    }

    /// Adds a finished round; returns true when this round ends the match, which happens once.
    pub fn record_summary(&mut self, round: RoundSummary) -> bool {
        if self.complete {
            return false;
        }
        let result = round.result.clone();
        let ends_match = round.ends_match;
        let defence = round.declaring_team.other();
        if self.individual.is_some() {
            self.rounds.push(round);
            self.complete = self.rounds.len() >= differenzler::DEALS;
            return self.complete;
        }
        if self.coiffeur {
            self.rounds.push(round);
            self.north_south = self.north_south.wrapping_add(result.north_south_awarded);
            self.east_west = self.east_west.wrapping_add(result.east_west_awarded);
            self.complete = self.rounds.len() >= COIFFEUR_DEALS;
            if self.complete && self.north_south == self.east_west {
                // A tie goes to the team that took the last trick of the last deal.
                self.decided_winner = Some(if result.north_south_dix_de_der > 0 {
                    Team::NorthSouth
                } else {
                    Team::EastWest
                });
            }
            return self.complete;
        }
        if let Some(multiplier) = round.multiplier {
            self.decided_winner = self.stoeck_weis_stich(&result, multiplier);
        }
        self.rounds.push(round);
        self.record(&result);
        if ends_match {
            self.complete = true;
            self.won_by_capot = Some(defence);
        }
        self.complete
    }

    /// Schieber (US-220): when both teams reach the target in this round, the one that reaches it first in the order
    /// Stöck, Weis, then tricks wins; on tricks alone, the higher total, and on an exact tie the team that took the last
    /// trick. `None` when at most one team reaches it.
    fn stoeck_weis_stich(&self, result: &RoundResult, multiplier: i32) -> Option<Team> {
        let target = self.target;
        let totals = (
            self.north_south + result.north_south_awarded,
            self.east_west + result.east_west_awarded,
        );
        if totals.0 < target || totals.1 < target {
            return None;
        }
        let steps = [
            (
                result.north_south_belote_bonus,
                result.east_west_belote_bonus,
            ),
            (
                result.north_south_announcements,
                result.east_west_announcements,
            ),
        ];
        let mut running = (self.north_south, self.east_west);
        for (north_south, east_west) in steps {
            running.0 += north_south * multiplier;
            running.1 += east_west * multiplier;
            match (running.0 >= target, running.1 >= target) {
                (true, false) => return Some(Team::NorthSouth),
                (false, true) => return Some(Team::EastWest),
                _ => {}
            }
        }
        Some(match totals.0.cmp(&totals.1) {
            std::cmp::Ordering::Greater => Team::NorthSouth,
            std::cmp::Ordering::Less => Team::EastWest,
            std::cmp::Ordering::Equal if result.north_south_dix_de_der > 0 => Team::NorthSouth,
            std::cmp::Ordering::Equal => Team::EastWest,
        })
    }

    pub fn record(&mut self, result: &RoundResult) {
        if self.complete {
            return;
        }
        self.north_south = self.north_south.wrapping_add(result.north_south_awarded);
        self.east_west = self.east_west.wrapping_add(result.east_west_awarded);
        if self.coiffeur {
            // A Coiffeur match ends on its twentieth round, which only `record_summary` counts.
            return;
        }
        self.complete = self.north_south.max(self.east_west) >= self.target
            && (self.north_south != self.east_west || self.decided_winner.is_some());
    }

    pub fn rounds(&self) -> &[RoundSummary] {
        &self.rounds
    }

    pub fn north_south(&self) -> i32 {
        self.north_south
    }

    pub fn east_west(&self) -> i32 {
        self.east_west
    }

    pub fn target(&self) -> i32 {
        self.target
    }

    /// The recap of the rounds played so far. The biggest round is the largest award of one team
    /// in one round; a tie goes to the earliest round, and within a round to North–South.
    /// Announcements count only when they scored, for the team of the declaring seat.
    pub fn recap(&self) -> MatchRecap {
        let mut biggest_round: Option<BiggestRound> = None;
        let mut announcements = TeamAnnouncements::default();
        for (index, round) in self.rounds.iter().enumerate() {
            let result = &round.result;
            for (team, points) in [
                (Team::NorthSouth, result.north_south_awarded),
                (Team::EastWest, result.east_west_awarded),
            ] {
                if biggest_round
                    .as_ref()
                    .is_none_or(|best| points > best.points)
                {
                    biggest_round = Some(BiggestRound {
                        round: index + 1,
                        team,
                        points,
                    });
                }
            }
            for declaration in result.announcements.iter().filter(|d| d.scored) {
                let counts = match Team::of(declaration.seat) {
                    Team::NorthSouth => &mut announcements.north_south,
                    Team::EastWest => &mut announcements.east_west,
                };
                for announcement in &declaration.announcements {
                    counts.add(announcement.kind);
                }
            }
        }
        MatchRecap {
            rounds: self.rounds.len(),
            biggest_round,
            announcements,
        }
    }

    pub fn complete(&self) -> bool {
        self.complete
    }

    /// The winning team of a complete match; `None` while it runs and in an individual match.
    pub fn winner(&self) -> Option<Team> {
        if !self.complete || self.individual.is_some() {
            return None;
        }
        if let Some(team) = self.won_by_capot.or(self.decided_winner) {
            return Some(team);
        }
        Some(if self.north_south > self.east_west {
            Team::NorthSouth
        } else {
            Team::EastWest
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::announcements::{Announcement, AnnouncementKind};
    use crate::card::{Team, Trump};
    use crate::scoring::Declaration;

    fn round(north_south_awarded: i32, east_west_awarded: i32) -> RoundResult {
        RoundResult {
            north_south_card_points: 0,
            east_west_card_points: 0,
            north_south_dix_de_der: 0,
            east_west_dix_de_der: 0,
            north_south_belote_bonus: 0,
            east_west_belote_bonus: 0,
            contract_made: true,
            north_south_awarded,
            east_west_awarded,
            north_south_bid: 0,
            east_west_bid: 0,
            capot_team: None,
            north_south_announcements: 0,
            east_west_announcements: 0,
            announcements: vec![],
        }
    }

    fn summary(result: RoundResult) -> RoundSummary {
        RoundSummary {
            recontra: false,
            doublings: 0,
            ends_match: false,
            multiplier: None,
            pushed: false,
            coiffeur: None,
            differenzler: None,
            declaring_team: Team::NorthSouth,
            trump: Trump::Hearts,
            contract_value: Some(80),
            coinched: false,
            result,
        }
    }

    #[test]
    fn serializes_its_fields_in_camel_case() {
        let json = serde_json::to_value(MatchScore::new()).unwrap();
        let mut keys: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            ["complete", "eastWest", "northSouth", "rounds", "target"]
        );
    }

    #[test]
    fn plays_to_one_thousand_points_by_default() {
        assert_eq!(MatchScore::new().target(), 1_000);
        assert_eq!(MatchScore::default().target(), 1_000);
    }

    #[test]
    fn contree_defaults_to_2000_and_classic_to_1000() {
        assert_eq!(default_target(Variant::Classic), 1_000);
        assert_eq!(default_target(Variant::Contree), 2_000);
        assert_eq!(MatchScore::for_variant(Variant::Classic).target(), 1_000);
        assert_eq!(MatchScore::for_variant(Variant::Contree).target(), 2_000);
        assert!(TARGETS.contains(&default_target(Variant::Contree)));
    }

    #[test]
    fn ends_the_match_when_a_team_reaches_each_target() {
        for target in TARGETS {
            let mut score = MatchScore::to(target).unwrap();
            score.record(&round(target - 1, 0));
            assert!(!score.complete(), "{} of {target}", target - 1);
            score.record(&round(1, 0));
            assert!(score.complete(), "{target} of {target}");
            assert_eq!(score.target(), target);
        }
    }

    #[test]
    fn a_tie_at_five_hundred_plays_on() {
        let mut score = MatchScore::to(500).unwrap();
        score.record(&round(520, 520));
        assert!(!score.complete());
        score.record(&round(0, 162));
        assert_eq!(score.winner(), Some(Team::EastWest));
    }

    #[test]
    fn refuses_a_target_that_is_not_offered() {
        for target in [0, 750, 1_001, 3_500, -500] {
            assert_eq!(MatchScore::to(target), None, "{target}");
        }
    }

    #[test]
    fn ends_the_match_when_a_team_reaches_one_thousand_points() {
        let mut score = MatchScore::new();
        score.record(&round(1_000, 0));
        assert_eq!(score.north_south(), 1_000);
        assert!(score.complete());
        assert_eq!(score.winner(), Some(Team::NorthSouth));
    }

    #[test]
    fn the_match_goes_on_below_one_thousand_points() {
        let mut score = MatchScore::new();
        score.record(&round(500, 162));
        score.record(&round(490, 0));
        assert_eq!(score.north_south(), 990);
        assert!(!score.complete());
        assert_eq!(score.winner(), None);
    }

    #[test]
    fn when_both_teams_pass_one_thousand_the_higher_score_wins() {
        let mut score = MatchScore::new();
        score.record(&round(950, 900));
        score.record(&round(60, 162));
        assert!(score.complete());
        assert_eq!(score.winner(), Some(Team::EastWest));
    }

    #[test]
    fn an_exact_tie_above_one_thousand_is_settled_by_another_round() {
        let mut score = MatchScore::new();
        score.record(&round(950, 950));
        score.record(&round(81, 81));
        assert!(!score.complete(), "a tie at 1,031 has no winner yet");
        score.record(&round(162, 0));
        assert!(score.complete());
        assert_eq!(score.winner(), Some(Team::NorthSouth));
    }

    #[test]
    fn rounds_after_the_end_of_the_match_are_ignored() {
        let mut score = MatchScore::new();
        score.record(&round(0, 1_000));
        score.record(&round(500, 0));
        assert_eq!(score.north_south(), 0);
        assert_eq!(score.winner(), Some(Team::EastWest));
    }

    #[test]
    fn keeps_the_rounds_and_says_once_that_the_match_has_ended() {
        let mut score = MatchScore::new();
        let first = summary(round(600, 0));
        let second = summary(round(500, 100));

        assert!(!score.record_summary(first.clone()));
        assert!(
            score.record_summary(second.clone()),
            "this round ends the match"
        );
        assert!(
            !score.record_summary(summary(round(0, 162))),
            "a won match takes no more rounds"
        );

        assert_eq!(score.rounds(), [first, second]);
        assert_eq!(score.north_south(), 1_100);
    }
    fn declaration(seat: usize, kind: AnnouncementKind, scored: bool) -> Declaration {
        Declaration {
            seat,
            announcements: vec![Announcement {
                kind,
                cards: vec![],
                value: 20,
                suit: None,
            }],
            scored,
        }
    }

    fn recorded(rounds: Vec<RoundResult>) -> MatchScore {
        let mut score = MatchScore::to(2_000).unwrap();
        for result in rounds {
            score.record_summary(summary(result));
        }
        score
    }

    #[test]
    fn recap_counts_the_rounds() {
        let score = recorded(vec![round(90, 72), round(40, 100), round(70, 70)]);
        assert_eq!(score.recap().rounds, 3);

        let empty = MatchScore::new().recap();
        assert_eq!(empty.rounds, 0);
        assert_eq!(empty.biggest_round, None);
    }

    #[test]
    fn the_biggest_round_is_the_largest_award_of_one_team() {
        let score = recorded(vec![round(90, 72), round(40, 182), round(100, 62)]);
        assert_eq!(
            score.recap().biggest_round,
            Some(BiggestRound {
                round: 2,
                team: Team::EastWest,
                points: 182
            })
        );
    }

    #[test]
    fn a_tie_goes_to_the_earliest_round_and_to_north_south() {
        let across_rounds = recorded(vec![round(100, 62), round(62, 100)]);
        assert_eq!(
            across_rounds.recap().biggest_round,
            Some(BiggestRound {
                round: 1,
                team: Team::NorthSouth,
                points: 100
            })
        );

        let within_a_round = recorded(vec![round(80, 80)]);
        assert_eq!(
            within_a_round.recap().biggest_round,
            Some(BiggestRound {
                round: 1,
                team: Team::NorthSouth,
                points: 80
            })
        );
    }

    #[test]
    fn only_scored_announcements_count_by_the_team_of_the_seat() {
        let mut result = round(100, 62);
        result.announcements = vec![
            declaration(0, AnnouncementKind::Tierce, true),
            declaration(3, AnnouncementKind::Carre, true),
            declaration(2, AnnouncementKind::Cent, false),
        ];
        let recap = recorded(vec![result]).recap();

        assert_eq!(recap.announcements.north_south.tierce, 1);
        assert_eq!(recap.announcements.east_west.carre, 1);
        assert_eq!(recap.announcements.north_south.cent, 0);
        assert_eq!(recap.announcements.east_west.tierce, 0);
    }

    #[test]
    fn the_recap_serializes_in_camel_case() {
        let mut result = round(100, 62);
        result.announcements = vec![declaration(0, AnnouncementKind::Carre, true)];
        let json = serde_json::to_value(recorded(vec![result]).recap()).unwrap();

        assert_eq!(json["rounds"], 1);
        assert_eq!(json["biggestRound"]["round"], 1);
        assert_eq!(json["biggestRound"]["team"], "North–South");
        assert_eq!(json["biggestRound"]["points"], 100);
        assert_eq!(json["announcements"]["northSouth"]["carre"], 1);
        assert_eq!(json["announcements"]["eastWest"]["tierce"], 0);
    }

    fn individual_summary(dealer: usize, points: [u16; 3]) -> RoundSummary {
        let mut round = summary(round(0, 0));
        round.differenzler = Some(crate::differenzler::DifferenzlerRound {
            dealer,
            predictions: vec![50, 50, 50],
            points: points.to_vec(),
        });
        round
    }

    #[test]
    fn an_individual_match_ends_after_twelve_deals_with_no_winning_team() {
        let mut score = MatchScore::differenzler(3);
        for deal in 0..11 {
            assert!(!score.record_summary(individual_summary(deal % 3, [50, 40, 67])));
        }
        assert!(!score.complete());
        assert!(score.record_summary(individual_summary(2, [50, 40, 67])));
        assert!(score.complete());
        assert_eq!(score.winner(), None);
        assert_eq!((score.north_south(), score.east_west()), (0, 0));
        let standings = score.standings().unwrap();
        assert_eq!(standings[0].seat, 0);
        assert_eq!(standings[2].total, 12 * 17);
        assert_eq!(MatchScore::new().standings(), None);
    }

    #[test]
    fn an_old_round_summary_reads_without_the_record() {
        let mut json = serde_json::to_value(summary(round(162, 0))).unwrap();
        assert!(json.get("differenzler").is_none());
        json.as_object_mut().unwrap().remove("pushed");
        let read: RoundSummary = serde_json::from_value(json).unwrap();
        assert_eq!(read.differenzler, None);
    }
}
