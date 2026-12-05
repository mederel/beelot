//! The `tournament`, `tournament_entry` and `tournament_match` tables (US-232): a club's single-elimination bracket of
//! pairs, from the registration to the champions. The bracket itself is `crate::tournament`.

use sqlx::{FromRow, MySqlConnection, MySqlPool};
use time::{OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;

use super::{DbUuid, from_utc, id, utc};
use crate::tournament;

/// A tournament's name is at most as long as a player's name.
pub const NAME_MAX: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Pairs may register.
    Open,
    Running,
    Finished,
    /// Started with fewer than two pairs.
    Cancelled,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::Running => "running",
            Status::Finished => "finished",
            Status::Cancelled => "cancelled",
        }
    }

    fn parse(text: &str) -> Status {
        match text {
            "running" => Status::Running,
            "finished" => Status::Finished,
            "cancelled" => Status::Cancelled,
            _ => Status::Open,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tournament {
    pub id: Uuid,
    pub club: Uuid,
    pub name: String,
    pub starts_at: OffsetDateTime,
    pub status: Status,
    /// The seed of the winning pair once the tournament is finished.
    pub champion_seed: Option<u32>,
    pub created_at: OffsetDateTime,
}

/// A pair of club members: the captain registered, and named the partner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub captain: Uuid,
    pub captain_name: String,
    pub partner: Uuid,
    pub partner_name: String,
    /// Set when the tournament starts: 0 is the first pair to have registered.
    pub seed: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchRow {
    pub round: u32,
    pub slot: u32,
    pub a: Option<u32>,
    pub b: Option<u32>,
    pub winner: Option<u32>,
    /// The recorded match that decided it; none for a result the owner gave.
    pub match_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registered {
    Done,
    /// The tournament is not open, or does not exist.
    Closed,
    /// One of the two players is already in a pair of this tournament.
    Busy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Started {
    Done,
    NotOpen,
    /// Fewer than two pairs: nothing changed.
    TooFew,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decided {
    Done,
    NoSuchMatch,
    /// The tournament is not running, a side is still unknown, or the winner is not one of the sides.
    NotReady,
    AlreadyDecided,
}

#[derive(FromRow)]
struct TournamentRow {
    id: DbUuid,
    club_id: DbUuid,
    name: String,
    starts_at: PrimitiveDateTime,
    status: String,
    champion_seed: Option<i32>,
    created_at: PrimitiveDateTime,
}

impl From<TournamentRow> for Tournament {
    fn from(row: TournamentRow) -> Self {
        Tournament {
            id: row.id.0,
            club: row.club_id.0,
            name: row.name,
            starts_at: from_utc(row.starts_at),
            status: Status::parse(&row.status),
            champion_seed: row.champion_seed.map(seed),
            created_at: from_utc(row.created_at),
        }
    }
}

#[derive(FromRow)]
struct EntryRow {
    captain: DbUuid,
    captain_name: String,
    partner: DbUuid,
    partner_name: String,
    seed: Option<i32>,
}

#[derive(FromRow)]
struct MatchSql {
    round_no: i32,
    slot: i32,
    seed_a: Option<i32>,
    seed_b: Option<i32>,
    winner_seed: Option<i32>,
    match_id: Option<DbUuid>,
}

/// A running match with the players of both sides, for finding the one a finished table decides.
#[derive(FromRow)]
struct OpenMatch {
    tournament_id: DbUuid,
    round_no: i32,
    slot: i32,
    seed_a: i32,
    seed_b: i32,
    a_captain: DbUuid,
    a_partner: DbUuid,
    b_captain: DbUuid,
    b_partner: DbUuid,
}

fn seed(value: i32) -> u32 {
    u32::try_from(value).unwrap_or_default()
}

fn column(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

/// Schedules a tournament of the club, open for registration.
pub async fn create(
    pool: &MySqlPool,
    club: Uuid,
    name: &str,
    starts_at: OffsetDateTime,
    now: OffsetDateTime,
) -> sqlx::Result<Tournament> {
    crate::traces::db("tournaments.create", async move {
        let tournament = Tournament {
            id: Uuid::new_v4(),
            club,
            name: name.to_string(),
            starts_at,
            status: Status::Open,
            champion_seed: None,
            created_at: now,
        };
        sqlx::query(
            "INSERT INTO tournament (id, club_id, name, starts_at, status, created_at) \
             VALUES (?, ?, ?, ?, 'open', ?)",
        )
        .bind(id(tournament.id))
        .bind(id(club))
        .bind(name)
        .bind(utc(starts_at))
        .bind(utc(now))
        .execute(pool)
        .await?;
        Ok(tournament)
    })
    .await
}

pub async fn find(pool: &MySqlPool, tournament: Uuid) -> sqlx::Result<Option<Tournament>> {
    crate::traces::db("tournaments.find", async move {
        let row: Option<TournamentRow> = sqlx::query_as(
            "SELECT id, club_id, name, starts_at, status, champion_seed, created_at \
             FROM tournament WHERE id = ?",
        )
        .bind(id(tournament))
        .fetch_optional(pool)
        .await?;
        Ok(row.map(Tournament::from))
    })
    .await
}

/// The club's tournaments, the latest start first.
pub async fn of_club(pool: &MySqlPool, club: Uuid) -> sqlx::Result<Vec<Tournament>> {
    crate::traces::db("tournaments.of_club", async move {
        let rows: Vec<TournamentRow> = sqlx::query_as(
            "SELECT id, club_id, name, starts_at, status, champion_seed, created_at \
             FROM tournament WHERE club_id = ? ORDER BY starts_at DESC, id",
        )
        .bind(id(club))
        .fetch_all(pool)
        .await?;
        Ok(rows.into_iter().map(Tournament::from).collect())
    })
    .await
}

/// The pairs, in the order they registered.
pub async fn entries(pool: &MySqlPool, tournament: Uuid) -> sqlx::Result<Vec<Entry>> {
    crate::traces::db("tournaments.entries", async move {
        let rows: Vec<EntryRow> = sqlx::query_as(
            "SELECT e.captain, c.display_name AS captain_name, e.partner, \
             p.display_name AS partner_name, e.seed FROM tournament_entry e \
             JOIN account c ON c.id = e.captain JOIN account p ON p.id = e.partner \
             WHERE e.tournament_id = ? ORDER BY e.registered_at, e.captain",
        )
        .bind(id(tournament))
        .fetch_all(pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| Entry {
                captain: row.captain.0,
                captain_name: row.captain_name,
                partner: row.partner.0,
                partner_name: row.partner_name,
                seed: row.seed.map(seed),
            })
            .collect())
    })
    .await
}

/// The bracket's matches, by round then slot.
pub async fn matches(pool: &MySqlPool, tournament: Uuid) -> sqlx::Result<Vec<MatchRow>> {
    crate::traces::db("tournaments.matches", async move {
        let rows: Vec<MatchSql> = sqlx::query_as(
            "SELECT round_no, slot, seed_a, seed_b, winner_seed, match_id FROM tournament_match \
             WHERE tournament_id = ? ORDER BY round_no, slot",
        )
        .bind(id(tournament))
        .fetch_all(pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| MatchRow {
                round: seed(row.round_no),
                slot: seed(row.slot),
                a: row.seed_a.map(seed),
                b: row.seed_b.map(seed),
                winner: row.winner_seed.map(seed),
                match_id: row.match_id.map(|found| found.0),
            })
            .collect())
    })
    .await
}

/// Registers the pair while the tournament is open; neither player may be in another pair of it.
pub async fn register(
    pool: &MySqlPool,
    tournament: Uuid,
    captain: Uuid,
    partner: Uuid,
    now: OffsetDateTime,
) -> sqlx::Result<Registered> {
    crate::traces::db("tournaments.register", async move {
        let mut tx = pool.begin().await?;
        if status_of(&mut tx, tournament).await? != Some(Status::Open) {
            return Ok(Registered::Closed);
        }
        let taken: Option<(i32,)> = sqlx::query_as(
            "SELECT 1 FROM tournament_entry WHERE tournament_id = ? \
             AND (captain IN (?, ?) OR partner IN (?, ?)) LIMIT 1",
        )
        .bind(id(tournament))
        .bind(id(captain))
        .bind(id(partner))
        .bind(id(captain))
        .bind(id(partner))
        .fetch_optional(&mut *tx)
        .await?;
        if taken.is_some() {
            return Ok(Registered::Busy);
        }
        sqlx::query(
            "INSERT INTO tournament_entry (tournament_id, captain, partner, registered_at) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(id(tournament))
        .bind(id(captain))
        .bind(id(partner))
        .bind(utc(now))
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(Registered::Done)
    })
    .await
}

/// Withdraws the pair the account is in, while the tournament is open.
pub async fn unregister(pool: &MySqlPool, tournament: Uuid, account: Uuid) -> sqlx::Result<bool> {
    crate::traces::db("tournaments.unregister", async move {
        let done = sqlx::query(
            "DELETE e FROM tournament_entry e JOIN tournament t ON t.id = e.tournament_id \
             WHERE e.tournament_id = ? AND t.status = 'open' AND (e.captain = ? OR e.partner = ?)",
        )
        .bind(id(tournament))
        .bind(id(account))
        .bind(id(account))
        .execute(pool)
        .await?;
        Ok(done.rows_affected() > 0)
    })
    .await
}

/// Closes the registration and builds the bracket; the pairs are seeded in the order they registered.
pub async fn start(pool: &MySqlPool, tournament: Uuid) -> sqlx::Result<Started> {
    crate::traces::db("tournaments.start", async move {
        let mut tx = pool.begin().await?;
        let started = start_in(&mut tx, tournament).await?;
        if started == Started::Done {
            tx.commit().await?;
        }
        Ok(started)
    })
    .await
}

/// Starts the open tournaments whose time has come, and cancels those with fewer than two pairs; how many started.
pub async fn start_due(pool: &MySqlPool, now: OffsetDateTime) -> sqlx::Result<usize> {
    crate::traces::db("tournaments.start_due", async move {
        let due: Vec<(DbUuid,)> = sqlx::query_as(
            "SELECT id FROM tournament WHERE status = 'open' AND starts_at <= ? ORDER BY starts_at",
        )
        .bind(utc(now))
        .fetch_all(pool)
        .await?;
        let mut started = 0;
        for (tournament,) in due {
            let mut tx = pool.begin().await?;
            match start_in(&mut tx, tournament.0).await? {
                Started::Done => started += 1,
                Started::TooFew => {
                    sqlx::query("UPDATE tournament SET status = 'cancelled' WHERE id = ?")
                        .bind(id(tournament.0))
                        .execute(&mut *tx)
                        .await?;
                }
                Started::NotOpen => {}
            }
            tx.commit().await?;
        }
        Ok(started)
    })
    .await
}

/// Records the winner (a seed) of a match, by the owner's word, and moves it on.
pub async fn set_winner(
    pool: &MySqlPool,
    tournament: Uuid,
    round: u32,
    slot: u32,
    winner: u32,
) -> sqlx::Result<Decided> {
    crate::traces::db("tournaments.set_winner", async move {
        let mut tx = pool.begin().await?;
        let decided = decide(&mut tx, tournament, round, slot, winner, None).await?;
        if decided == Decided::Done {
            tx.commit().await?;
        }
        Ok(decided)
    })
    .await
}

/// A finished table decides the running tournament match between exactly its two teams, if there is one: `pairs` are
/// the accounts of the North-South and the East-West teams, and `north_south_won` says which one won. Whether anything
/// was decided is returned.
pub async fn apply_finished(
    db: &mut MySqlConnection,
    match_id: Uuid,
    pairs: [[Uuid; 2]; 2],
    north_south_won: bool,
) -> sqlx::Result<bool> {
    crate::traces::db("tournaments.apply_finished", async move {
        let same = |captain: Uuid, partner: Uuid, pair: [Uuid; 2]| {
            captain != partner && pair.contains(&captain) && pair.contains(&partner)
        };
        let players = pairs.concat();
        let candidates: Vec<OpenMatch> = sqlx::query_as(
            "SELECT m.tournament_id, m.round_no, m.slot, m.seed_a, m.seed_b, \
             ea.captain AS a_captain, ea.partner AS a_partner, \
             eb.captain AS b_captain, eb.partner AS b_partner \
             FROM tournament_match m JOIN tournament t ON t.id = m.tournament_id \
             JOIN tournament_entry ea ON ea.tournament_id = m.tournament_id AND ea.seed = m.seed_a \
             JOIN tournament_entry eb ON eb.tournament_id = m.tournament_id AND eb.seed = m.seed_b \
             WHERE t.status = 'running' AND m.winner_seed IS NULL \
             AND (ea.captain IN (?, ?, ?, ?) OR ea.partner IN (?, ?, ?, ?))",
        )
        .bind(id(players[0]))
        .bind(id(players[1]))
        .bind(id(players[2]))
        .bind(id(players[3]))
        .bind(id(players[0]))
        .bind(id(players[1]))
        .bind(id(players[2]))
        .bind(id(players[3]))
        .fetch_all(&mut *db)
        .await?;
        let (winners, losers) = if north_south_won {
            (pairs[0], pairs[1])
        } else {
            (pairs[1], pairs[0])
        };
        for candidate in candidates {
            let a = (candidate.a_captain.0, candidate.a_partner.0);
            let b = (candidate.b_captain.0, candidate.b_partner.0);
            let winner = if same(a.0, a.1, winners) && same(b.0, b.1, losers) {
                candidate.seed_a
            } else if same(b.0, b.1, winners) && same(a.0, a.1, losers) {
                candidate.seed_b
            } else {
                continue;
            };
            let decided = decide(
                db,
                candidate.tournament_id.0,
                seed(candidate.round_no),
                seed(candidate.slot),
                seed(winner),
                Some(match_id),
            )
            .await?;
            return Ok(decided == Decided::Done);
        }
        Ok(false)
    })
    .await
}

async fn status_of(db: &mut MySqlConnection, tournament: Uuid) -> sqlx::Result<Option<Status>> {
    let status: Option<(String,)> =
        sqlx::query_as("SELECT status FROM tournament WHERE id = ? FOR UPDATE")
            .bind(id(tournament))
            .fetch_optional(db)
            .await?;
    Ok(status.map(|(status,)| Status::parse(&status)))
}

/// Seeds the pairs and writes the bracket, in the caller's transaction. Nothing is written unless `Done`.
async fn start_in(db: &mut MySqlConnection, tournament: Uuid) -> sqlx::Result<Started> {
    if status_of(db, tournament).await? != Some(Status::Open) {
        return Ok(Started::NotOpen);
    }
    let captains: Vec<(DbUuid,)> = sqlx::query_as(
        "SELECT captain FROM tournament_entry WHERE tournament_id = ? \
         ORDER BY registered_at, captain",
    )
    .bind(id(tournament))
    .fetch_all(&mut *db)
    .await?;
    let Ok(pairs) = u32::try_from(captains.len()) else {
        return Ok(Started::TooFew);
    };
    if pairs < 2 {
        return Ok(Started::TooFew);
    }
    for (position, (captain,)) in captains.iter().enumerate() {
        sqlx::query("UPDATE tournament_entry SET seed = ? WHERE tournament_id = ? AND captain = ?")
            .bind(position as i32)
            .bind(id(tournament))
            .bind(id(captain.0))
            .execute(&mut *db)
            .await?;
    }
    for m in tournament::bracket(pairs) {
        sqlx::query(
            "INSERT INTO tournament_match \
             (tournament_id, round_no, slot, seed_a, seed_b, winner_seed) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id(tournament))
        .bind(column(m.round))
        .bind(column(m.slot))
        .bind(m.a.map(column))
        .bind(m.b.map(column))
        .bind(m.winner.map(column))
        .execute(&mut *db)
        .await?;
    }
    sqlx::query("UPDATE tournament SET status = 'running' WHERE id = ?")
        .bind(id(tournament))
        .execute(&mut *db)
        .await?;
    Ok(Started::Done)
}

/// Records the winner of a match and puts it in the next one, or makes it the champion after the final.
async fn decide(
    db: &mut MySqlConnection,
    tournament: Uuid,
    round: u32,
    slot: u32,
    winner: u32,
    match_id: Option<Uuid>,
) -> sqlx::Result<Decided> {
    if status_of(db, tournament).await? != Some(Status::Running) {
        return Ok(Decided::NotReady);
    }
    let found: Option<MatchSql> = sqlx::query_as(
        "SELECT round_no, slot, seed_a, seed_b, winner_seed, match_id FROM tournament_match \
         WHERE tournament_id = ? AND round_no = ? AND slot = ? FOR UPDATE",
    )
    .bind(id(tournament))
    .bind(column(round))
    .bind(column(slot))
    .fetch_optional(&mut *db)
    .await?;
    let Some(found) = found else {
        return Ok(Decided::NoSuchMatch);
    };
    if found.winner_seed.is_some() {
        return Ok(Decided::AlreadyDecided);
    }
    let sides = [found.seed_a, found.seed_b];
    if sides.contains(&None) || !sides.contains(&Some(column(winner))) {
        return Ok(Decided::NotReady);
    }
    sqlx::query(
        "UPDATE tournament_match SET winner_seed = ?, match_id = ? \
         WHERE tournament_id = ? AND round_no = ? AND slot = ?",
    )
    .bind(column(winner))
    .bind(match_id.map(id))
    .bind(id(tournament))
    .bind(column(round))
    .bind(column(slot))
    .execute(&mut *db)
    .await?;
    let (last,): (Option<i32>,) =
        sqlx::query_as("SELECT MAX(round_no) FROM tournament_match WHERE tournament_id = ?")
            .bind(id(tournament))
            .fetch_one(&mut *db)
            .await?;
    let rounds = seed(last.unwrap_or_default()) + 1;
    match tournament::next(round, slot, rounds) {
        Some((next_round, next_slot, is_a)) => {
            let query = if is_a {
                "UPDATE tournament_match SET seed_a = ? \
                 WHERE tournament_id = ? AND round_no = ? AND slot = ?"
            } else {
                "UPDATE tournament_match SET seed_b = ? \
                 WHERE tournament_id = ? AND round_no = ? AND slot = ?"
            };
            sqlx::query(query)
                .bind(column(winner))
                .bind(id(tournament))
                .bind(column(next_round))
                .bind(column(next_slot))
                .execute(&mut *db)
                .await?;
        }
        None => {
            sqlx::query(
                "UPDATE tournament SET status = 'finished', champion_seed = ? WHERE id = ?",
            )
            .bind(column(winner))
            .bind(id(tournament))
            .execute(&mut *db)
            .await?;
        }
    }
    Ok(Decided::Done)
}
