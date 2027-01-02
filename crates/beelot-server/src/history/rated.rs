//! Public matches change the players' ratings (US-068). Only a finished public match with every seat held by a human (four, or two in Klaberjass) counts:
//! matches with bots, private tables and solo games never do, and an abandoned match is never recorded. A guest or a
//! deleted account takes part with a new player's rating but keeps none.

use beelot_game::{Team, Variant};
use sqlx::MySqlConnection;
use uuid::Uuid;

use crate::db::matches::{StoredMatch, variant_code};
use crate::db::ratings::{self, StoredRating};
use crate::rating::Glicko;
use crate::season::Season;
use crate::tables::finished::Mode;

/// Whether the match is one that moves ratings.
pub fn is_rated(stored: &StoredMatch) -> bool {
    // Differenzler is played by everyone for themselves (US-222), and no individual match is rated: there are no teams.
    stored.variant != Variant::Differenzler
        && stored.mode == Mode::Public
        && stored.winning_team.is_some()
        && stored.seats.len() == stored.variant.seat_count()
        && stored.seats.iter().all(|seat| !seat.bot)
}

fn other(team: Team) -> Team {
    match team {
        Team::NorthSouth => Team::EastWest,
        Team::EastWest => Team::NorthSouth,
    }
}

struct Player {
    account: Option<Uuid>,
    team: Team,
    glicko: Glicko,
    matches: i32,
    /// The player's rating in the season of the match, which starts afresh each season (US-230).
    in_season: Glicko,
    season_matches: i32,
}

/// Rates every signed-in player of the match against the opposing team, inside the transaction that stores it.
pub async fn apply(db: &mut MySqlConnection, stored: &StoredMatch) -> sqlx::Result<()> {
    if !is_rated(stored) {
        return Ok(());
    }
    let variant = variant_code(stored.variant);
    // A match counts for the season in which it ended, even when it began in the previous one.
    let season = Season::of(stored.ended_at);
    let mut players = Vec::with_capacity(stored.seats.len());
    for seat in &stored.seats {
        let known = match seat.account {
            Some(account) => ratings::find(&mut *db, account, variant).await?,
            None => None,
        };
        let known_in_season = match seat.account {
            Some(account) => ratings::find_in_season(&mut *db, account, variant, season).await?,
            None => None,
        };
        players.push(Player {
            account: seat.account,
            team: seat.team.expect("a rated match has teams"),
            glicko: known.as_ref().map_or(Glicko::NEW, |rating| rating.glicko),
            matches: known.map_or(0, |rating| rating.matches),
            in_season: known_in_season
                .as_ref()
                .map_or(Glicko::NEW, |rating| rating.glicko),
            season_matches: known_in_season.map_or(0, |rating| rating.matches),
        });
    }
    let team_rating = |team: Team, of: fn(&Player) -> Glicko| {
        let members: Vec<Glicko> = players
            .iter()
            .filter(|player| player.team == team)
            .map(of)
            .collect();
        Glicko::team(&members)
    };
    let all_time: fn(&Player) -> Glicko = |player| player.glicko;
    let seasonal: fn(&Player) -> Glicko = |player| player.in_season;
    let teams = |of| {
        (
            team_rating(Team::NorthSouth, of),
            team_rating(Team::EastWest, of),
        )
    };
    let (north_south, east_west) = teams(all_time);
    let (season_north_south, season_east_west) = teams(seasonal);
    for player in &players {
        let Some(account) = player.account else {
            continue;
        };
        let facing_north_south = other(player.team) == Team::NorthSouth;
        let opponents = if facing_north_south {
            north_south
        } else {
            east_west
        };
        let season_opponents = if facing_north_south {
            season_north_south
        } else {
            season_east_west
        };
        let score = if Some(player.team) == stored.winning_team {
            1.0
        } else {
            0.0
        };
        let updated = StoredRating {
            variant: variant.to_string(),
            glicko: player.glicko.after(opponents, score),
            matches: player.matches + 1,
        };
        ratings::save(&mut *db, account, &updated, stored.id, stored.ended_at).await?;
        let updated_in_season = StoredRating {
            variant: variant.to_string(),
            glicko: player.in_season.after(season_opponents, score),
            matches: player.season_matches + 1,
        };
        ratings::save_in_season(
            &mut *db,
            account,
            &updated_in_season,
            season,
            stored.ended_at,
        )
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::matches::StoredSeat;
    use time::OffsetDateTime;

    fn stored(mode: Mode, bots: usize) -> StoredMatch {
        StoredMatch {
            id: Uuid::nil(),
            ended_at: OffsetDateTime::UNIX_EPOCH,
            mode,
            variant: Variant::Classic,
            difficulty: None,
            north_south_score: 1000,
            east_west_score: 800,
            winning_team: Some(Team::NorthSouth),
            announcements: false,
            all_trumps: false,
            target: 1000,
            seats: (0..4)
                .map(|position| StoredSeat {
                    account: None,
                    name: format!("P{position}"),
                    team: Some(Team::of(position)),
                    bot: position < bots,
                    score: None,
                    place: None,
                })
                .collect(),
            rounds: Vec::new(),
        }
    }

    #[test]
    fn differenzler_is_never_rated() {
        let mut individual = stored(Mode::Public, 0);
        individual.variant = Variant::Differenzler;
        assert!(!is_rated(&individual));
    }

    #[test]
    fn an_offline_solo_game_with_four_humans_is_never_rated() {
        // A solo or pass-and-play game on a device (US-305) is stored as Solo: no rating, leaderboard or daily result
        // moves, even when every seat is held by a person.
        let offline = stored(Mode::Solo, 0);
        assert!(offline.seats.iter().all(|seat| !seat.bot));
        assert!(!is_rated(&offline));
    }

    #[test]
    fn only_public_matches_between_humans_are_rated() {
        assert!(is_rated(&stored(Mode::Public, 0)));
        assert!(!is_rated(&stored(Mode::Public, 1)));
        assert!(!is_rated(&stored(Mode::Private, 0)));
        assert!(!is_rated(&stored(Mode::Solo, 0)));
    }
}
