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
}

/// What a match moves: the all-time ratings, or those of one season (US-230).
#[derive(Clone, Copy)]
enum Scope<'a> {
    AllTime,
    Season(&'a str),
}

impl Scope<'_> {
    async fn find(
        self,
        db: &mut MySqlConnection,
        account: Uuid,
        variant: &str,
    ) -> sqlx::Result<Option<StoredRating>> {
        match self {
            Scope::AllTime => ratings::find(db, account, variant).await,
            Scope::Season(season) => ratings::find_season(db, account, season, variant).await,
        }
    }

    async fn save(
        self,
        db: &mut MySqlConnection,
        account: Uuid,
        rating: &StoredRating,
        stored: &StoredMatch,
    ) -> sqlx::Result<()> {
        match self {
            Scope::AllTime => ratings::save(db, account, rating, stored.id, stored.ended_at).await,
            Scope::Season(season) => {
                ratings::save_season(db, account, season, rating, stored.ended_at).await
            }
        }
    }
}

/// Rates every signed-in player of the match against the opposing team, inside the transaction that stores it: in the
/// all-time ratings and in those of the season the match ended in, as a whole (US-230).
pub async fn apply(db: &mut MySqlConnection, stored: &StoredMatch) -> sqlx::Result<()> {
    if !is_rated(stored) {
        return Ok(());
    }
    rate(db, stored, Scope::AllTime).await?;
    let season = Season::of(stored.ended_at).to_string();
    rate(db, stored, Scope::Season(&season)).await
}

async fn rate(
    db: &mut MySqlConnection,
    stored: &StoredMatch,
    scope: Scope<'_>,
) -> sqlx::Result<()> {
    let variant = variant_code(stored.variant);
    let mut players = Vec::with_capacity(stored.seats.len());
    for seat in &stored.seats {
        let known = match seat.account {
            Some(account) => scope.find(&mut *db, account, variant).await?,
            None => None,
        };
        players.push(Player {
            account: seat.account,
            team: seat.team.expect("a rated match has teams"),
            glicko: known.as_ref().map_or(Glicko::NEW, |rating| rating.glicko),
            matches: known.map_or(0, |rating| rating.matches),
        });
    }
    let team_rating = |team: Team| {
        let members: Vec<Glicko> = players
            .iter()
            .filter(|player| player.team == team)
            .map(|player| player.glicko)
            .collect();
        Glicko::team(&members)
    };
    let (north_south, east_west) = (team_rating(Team::NorthSouth), team_rating(Team::EastWest));
    for player in &players {
        let Some(account) = player.account else {
            continue;
        };
        let opponents = if other(player.team) == Team::NorthSouth {
            north_south
        } else {
            east_west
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
        scope.save(&mut *db, account, &updated, stored).await?;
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
    fn only_public_matches_between_humans_are_rated() {
        assert!(is_rated(&stored(Mode::Public, 0)));
        assert!(!is_rated(&stored(Mode::Public, 1)));
        assert!(!is_rated(&stored(Mode::Private, 0)));
        assert!(!is_rated(&stored(Mode::Solo, 0)));
    }
}
