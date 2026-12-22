//! The match history tables: `match_record`, `match_seat`, `match_round` and `match_round_seat`. Teams are stored as NORTH_SOUTH or
//! EAST_WEST, the rest as the enums' upper-case names.

use beelot_game::coiffeur::CoiffeurCell;
use std::collections::HashMap;

use beelot_game::{Difficulty, Team, Trump, Variant};
use sqlx::{FromRow, MySql, MySqlConnection, MySqlPool, QueryBuilder};
use time::{OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;

use super::{DbUuid, from_utc, id, utc};
use crate::tables::finished::Mode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSeat {
    pub account: Option<Uuid>,
    pub name: String,
    /// `None` in an individual match (US-222).
    pub team: Option<Team>,
    pub bot: bool,
    /// An individual match: the seat's total and place.
    pub score: Option<i32>,
    pub place: Option<i32>,
}

/// An individual match (US-222): what a seat predicted for a deal and what it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRoundSeat {
    pub prediction: i32,
    pub points: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRound {
    /// `None` in an individual match.
    pub declaring_team: Option<Team>,
    pub trump: Trump,
    pub contract_value: Option<i32>,
    pub coinched: bool,
    pub contract_made: bool,
    pub capot_team: Option<Team>,
    pub belote_team: Option<Team>,
    pub north_south_points: i32,
    pub east_west_points: i32,
    pub north_south_announcements: i32,
    pub east_west_announcements: i32,
    /// Coiffeur (US-221): the cell of the slate the round filled.
    pub coiffeur_cell: Option<CoiffeurCell>,
    /// An individual match: each seat's deal, in seat order; empty in a team match.
    pub seats: Vec<StoredRoundSeat>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredMatch {
    pub id: Uuid,
    pub ended_at: OffsetDateTime,
    pub mode: Mode,
    pub variant: Variant,
    pub difficulty: Option<Difficulty>,
    pub north_south_score: i32,
    pub east_west_score: i32,
    /// `None` in an individual match (US-222), whose seats have places instead.
    pub winning_team: Option<Team>,
    pub announcements: bool,
    /// Whether bids could name tout-atout and sans-atout.
    pub all_trumps: bool,
    /// The points the match was played to.
    pub target: i32,
    /// In play order, North first.
    pub seats: Vec<StoredSeat>,
    /// In the order played.
    pub rounds: Vec<StoredRound>,
}

pub fn team_code(team: Team) -> &'static str {
    match team {
        Team::NorthSouth => "NORTH_SOUTH",
        Team::EastWest => "EAST_WEST",
    }
}

fn team(code: &str) -> Team {
    if code.starts_with("NORTH") {
        Team::NorthSouth
    } else {
        Team::EastWest
    }
}

pub fn mode_code(mode: Mode) -> &'static str {
    match mode {
        Mode::Solo => "SOLO",
        Mode::Private => "PRIVATE",
        Mode::Public => "PUBLIC",
    }
}

fn mode(code: &str) -> Mode {
    match code {
        "PRIVATE" => Mode::Private,
        "PUBLIC" => Mode::Public,
        _ => Mode::Solo,
    }
}

pub fn variant_code(variant: Variant) -> &'static str {
    match variant {
        Variant::Classic => "CLASSIC",
        Variant::Contree => "CONTREE",
        Variant::Bela => "BELA",
        Variant::Bulgarian => "BULGARIAN",
        Variant::Klaberjass => "KLABERJASS",
        Variant::Klaverjas => "KLAVERJAS",
        Variant::BazarBlot => "BAZAR_BLOT",
        Variant::Pilotta => "PILOTTA",
        Variant::Schieber => "SCHIEBER",
        Variant::Coiffeur => "COIFFEUR",
        Variant::Differenzler => "DIFFERENZLER",
    }
}

fn variant(code: &str) -> Variant {
    match code {
        "CONTREE" => Variant::Contree,
        "BELA" => Variant::Bela,
        "BULGARIAN" => Variant::Bulgarian,
        "KLABERJASS" => Variant::Klaberjass,
        "KLAVERJAS" => Variant::Klaverjas,
        "BAZAR_BLOT" => Variant::BazarBlot,
        "PILOTTA" => Variant::Pilotta,
        "SCHIEBER" => Variant::Schieber,
        "COIFFEUR" => Variant::Coiffeur,
        "DIFFERENZLER" => Variant::Differenzler,
        _ => Variant::Classic,
    }
}

pub fn difficulty_code(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Relaxed => "RELAXED",
        Difficulty::Challenging => "CHALLENGING",
    }
}

fn difficulty(code: &str) -> Option<Difficulty> {
    match code {
        "RELAXED" => Some(Difficulty::Relaxed),
        "CHALLENGING" => Some(Difficulty::Challenging),
        _ => None,
    }
}

fn trump(code: &str) -> Trump {
    match code {
        "CLUBS" => Trump::Clubs,
        "DIAMONDS" => Trump::Diamonds,
        "SPADES" => Trump::Spades,
        "ALL_TRUMPS" => Trump::AllTrumps,
        "NO_TRUMPS" => Trump::NoTrumps,
        "BOTTOM_UP" => Trump::BottomUp,
        _ => Trump::Hearts,
    }
}

/// A Coiffeur cell's stored name, its wire name: `SPADES` to `JOKER2`.
pub fn cell_name(cell: CoiffeurCell) -> &'static str {
    match cell {
        CoiffeurCell::Spades => "SPADES",
        CoiffeurCell::Clubs => "CLUBS",
        CoiffeurCell::Diamonds => "DIAMONDS",
        CoiffeurCell::Hearts => "HEARTS",
        CoiffeurCell::Obenabe => "OBENABE",
        CoiffeurCell::Undenufe => "UNDENUFE",
        CoiffeurCell::Slalom => "SLALOM",
        CoiffeurCell::Gustav => "GUSTAV",
        CoiffeurCell::Joker1 => "JOKER1",
        CoiffeurCell::Joker2 => "JOKER2",
    }
}

fn cell(code: &str) -> Option<CoiffeurCell> {
    CoiffeurCell::ALL
        .into_iter()
        .find(|cell| cell_name(*cell) == code)
}

pub async fn exists(db: &mut MySqlConnection, match_id: Uuid) -> sqlx::Result<bool> {
    crate::traces::db("matches.exists", async move {
        let found: Option<i32> = sqlx::query_scalar("SELECT 1 FROM match_record WHERE id = ?")
            .bind(id(match_id))
            .fetch_optional(db)
            .await?;
        Ok(found.is_some())
    })
    .await
}

pub async fn insert(db: &mut MySqlConnection, stored: &StoredMatch) -> sqlx::Result<()> {
    crate::traces::db("matches.insert", async move {
        sqlx::query(
            "INSERT INTO match_record (id, ended_at, mode, variant, difficulty, north_south_score, \
        east_west_score, \
         winning_team, announcements, all_trumps, target) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id(stored.id))
        .bind(utc(stored.ended_at))
        .bind(mode_code(stored.mode))
        .bind(variant_code(stored.variant))
        .bind(stored.difficulty.map(difficulty_code))
        .bind(stored.north_south_score)
        .bind(stored.east_west_score)
        .bind(stored.winning_team.map(team_code))
        .bind(stored.announcements)
        .bind(stored.all_trumps)
        .bind(stored.target)
        .execute(&mut *db)
        .await?;
        for (position, seat) in stored.seats.iter().enumerate() {
            sqlx::query(
                "INSERT INTO match_seat (match_id, position, account_id, name, team, bot, score, \
            place) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(id(stored.id))
            .bind(position as i32)
            .bind(seat.account.map(id))
            .bind(&seat.name)
            .bind(seat.team.map(team_code))
            .bind(seat.bot)
            .bind(seat.score)
            .bind(seat.place)
            .execute(&mut *db)
            .await?;
        }
        for (index, round) in stored.rounds.iter().enumerate() {
            sqlx::query(
                "INSERT INTO match_round (match_id, round_index, declaring_team, trump, \
            contract_value, coinched, \
             contract_made, capot_team, belote_team, north_south_points, east_west_points, \
             north_south_announcements, east_west_announcements, coiffeur_cell) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(id(stored.id))
            .bind(index as i32)
            .bind(round.declaring_team.map(team_code))
            .bind(crate::tables::messages::trump_name(round.trump))
            .bind(round.contract_value)
            .bind(round.coinched)
            .bind(round.contract_made)
            .bind(round.capot_team.map(team_code))
            .bind(round.belote_team.map(team_code))
            .bind(round.north_south_points)
            .bind(round.east_west_points)
            .bind(round.north_south_announcements)
            .bind(round.east_west_announcements)
            .bind(round.coiffeur_cell.map(cell_name))
            .execute(&mut *db)
            .await?;
            for (position, seat) in round.seats.iter().enumerate() {
                sqlx::query(
                    "INSERT INTO match_round_seat (match_id, round_index, position, prediction, \
                points) VALUES (?, ?, ?, ?, ?)",
                )
                .bind(id(stored.id))
                .bind(index as i32)
                .bind(position as i32)
                .bind(seat.prediction)
                .bind(seat.points)
                .execute(&mut *db)
                .await?;
            }
        }
        Ok(())
    })
    .await
}

#[derive(FromRow)]
struct MatchRow {
    id: DbUuid,
    ended_at: PrimitiveDateTime,
    mode: String,
    variant: String,
    difficulty: Option<String>,
    north_south_score: i32,
    east_west_score: i32,
    winning_team: Option<String>,
    announcements: bool,
    all_trumps: bool,
    target: i32,
}

#[derive(FromRow)]
struct SeatRow {
    match_id: DbUuid,
    account_id: Option<DbUuid>,
    name: String,
    team: Option<String>,
    bot: bool,
    score: Option<i32>,
    place: Option<i32>,
}

#[derive(FromRow)]
struct RoundSeatRow {
    match_id: DbUuid,
    round_index: i32,
    prediction: i32,
    points: i32,
}

#[derive(FromRow)]
struct RoundRow {
    match_id: DbUuid,
    declaring_team: Option<String>,
    trump: String,
    contract_value: Option<i32>,
    coinched: bool,
    contract_made: bool,
    capot_team: Option<String>,
    belote_team: Option<String>,
    north_south_points: i32,
    east_west_points: i32,
    north_south_announcements: i32,
    east_west_announcements: i32,
    coiffeur_cell: Option<String>,
}

/// How many matches one query reads: the seats and rounds are asked for by at most this many ids.
pub const PAGE: usize = 200;

/// Where the next page of an account's matches starts: after the last match of the previous page.
pub type PageStart = (OffsetDateTime, Uuid);

/// The next `limit` matches in which the account held a seat, most recent first, with their seats and rounds, after the
/// match `after` (the first page when it is `None`). Matches are ordered by their end and then their id, so a page
/// never repeats or skips a match, whatever is stored between two pages.
pub async fn played_by_page(
    pool: &MySqlPool,
    account: Uuid,
    after: Option<PageStart>,
    limit: usize,
) -> sqlx::Result<Vec<StoredMatch>> {
    let read = read(pool, account, None, after, limit);
    crate::traces::db("matches.played_by_page", read).await
}

/// The match, when the account held a seat in it.
pub async fn played(
    pool: &MySqlPool,
    account: Uuid,
    match_id: Uuid,
) -> sqlx::Result<Option<StoredMatch>> {
    let read = read(pool, account, Some(match_id), None, 1);
    Ok(crate::traces::db("matches.played", read).await?.pop())
}

async fn read(
    pool: &MySqlPool,
    account: Uuid,
    only: Option<Uuid>,
    after: Option<PageStart>,
    limit: usize,
) -> sqlx::Result<Vec<StoredMatch>> {
    async {
        let mut query = QueryBuilder::<MySql>::new(
            "SELECT m.id, m.ended_at, m.mode, m.variant, m.difficulty, m.north_south_score, \
         m.east_west_score, m.winning_team, m.announcements, m.all_trumps, m.target FROM \
         match_record m \
         WHERE EXISTS (SELECT 1 FROM match_seat s WHERE s.match_id = m.id AND s.account_id = ",
        );
        query.push_bind(id(account)).push(")");
        if let Some(only) = only {
            query.push(" AND m.id = ").push_bind(id(only));
        }
        if let Some((ended_at, last)) = after {
            query
                .push(" AND (m.ended_at < ")
                .push_bind(utc(ended_at))
                .push(" OR (m.ended_at = ")
                .push_bind(utc(ended_at))
                .push(" AND m.id < ")
                .push_bind(id(last))
                .push("))");
        }
        query
            .push(" ORDER BY m.ended_at DESC, m.id DESC LIMIT ")
            .push_bind(limit as i64);
        let rows: Vec<MatchRow> = query.build_query_as().fetch_all(pool).await?;
        let mut matches: Vec<StoredMatch> = rows
            .into_iter()
            .map(|row| StoredMatch {
                id: row.id.0,
                ended_at: from_utc(row.ended_at),
                mode: mode(&row.mode),
                variant: variant(&row.variant),
                difficulty: row.difficulty.as_deref().and_then(difficulty),
                north_south_score: row.north_south_score,
                east_west_score: row.east_west_score,
                winning_team: row.winning_team.as_deref().map(team),
                announcements: row.announcements,
                all_trumps: row.all_trumps,
                target: row.target,
                seats: Vec::new(),
                rounds: Vec::new(),
            })
            .collect();
        if matches.is_empty() {
            return Ok(matches);
        }
        let index: HashMap<Uuid, usize> = matches
            .iter()
            .enumerate()
            .map(|(position, stored)| (stored.id, position))
            .collect();
        let ids = |builder: &mut QueryBuilder<MySql>| {
            let mut list = builder.separated(", ");
            for stored in &matches {
                list.push_bind(id(stored.id));
            }
            builder.push(")");
        };
        let mut seats = QueryBuilder::new(
            "SELECT match_id, account_id, name, team, bot, score, place FROM match_seat WHERE \
        match_id IN (",
        );
        ids(&mut seats);
        seats.push(" ORDER BY match_id, position");
        let seat_rows: Vec<SeatRow> = seats.build_query_as().fetch_all(pool).await?;
        let mut rounds = QueryBuilder::new(
            "SELECT match_id, declaring_team, trump, contract_value, coinched, contract_made, \
        capot_team, belote_team, \
         north_south_points, east_west_points, north_south_announcements, east_west_announcements, \
         coiffeur_cell FROM match_round WHERE match_id IN (",
        );
        ids(&mut rounds);
        rounds.push(" ORDER BY match_id, round_index");
        let round_rows: Vec<RoundRow> = rounds.build_query_as().fetch_all(pool).await?;
        let mut round_seats = QueryBuilder::new(
            "SELECT match_id, round_index, prediction, points FROM match_round_seat WHERE \
        match_id IN (",
        );
        ids(&mut round_seats);
        round_seats.push(" ORDER BY match_id, round_index, position");
        let round_seat_rows: Vec<RoundSeatRow> =
            round_seats.build_query_as().fetch_all(pool).await?;
        for row in seat_rows {
            matches[index[&row.match_id.0]].seats.push(StoredSeat {
                account: row.account_id.map(|account| account.0),
                name: row.name,
                team: row.team.as_deref().map(team),
                bot: row.bot,
                score: row.score,
                place: row.place,
            });
        }
        for row in round_rows {
            matches[index[&row.match_id.0]].rounds.push(StoredRound {
                declaring_team: row.declaring_team.as_deref().map(team),
                seats: Vec::new(),
                trump: trump(&row.trump),
                contract_value: row.contract_value,
                coinched: row.coinched,
                contract_made: row.contract_made,
                capot_team: row.capot_team.as_deref().map(team),
                belote_team: row.belote_team.as_deref().map(team),
                north_south_points: row.north_south_points,
                east_west_points: row.east_west_points,
                north_south_announcements: row.north_south_announcements,
                east_west_announcements: row.east_west_announcements,
                coiffeur_cell: row.coiffeur_cell.as_deref().and_then(cell),
            });
        }
        // A match's rounds are numbered from 0 in the order they were read.
        for row in round_seat_rows {
            matches[index[&row.match_id.0]].rounds[row.round_index as usize]
                .seats
                .push(StoredRoundSeat {
                    prediction: row.prediction,
                    points: row.points,
                });
        }
        Ok(matches)
    }
    .await
}

/// Every match in which the account held a seat, most recent first, read page by page. For callers that need them all,
/// such as the export of the player's data; the statistics read the pages one at a time instead.
pub async fn played_by(pool: &MySqlPool, account: Uuid) -> sqlx::Result<Vec<StoredMatch>> {
    crate::traces::db("matches.played_by", async move {
        let mut all = Vec::new();
        let mut after = None;
        loop {
            let page = played_by_page(pool, account, after, PAGE).await?;
            let full = page.len() == PAGE;
            after = page.last().map(|last| (last.ended_at, last.id));
            all.extend(page);
            if !full {
                return Ok(all);
            }
        }
    })
    .await
}

/// Renames the account's match seats and unlinks them from it: the other players keep the match in their history.
pub async fn anonymize_seats<'c>(
    db: impl sqlx::Executor<'c, Database = MySql>,
    account: Uuid,
    name: &str,
) -> sqlx::Result<()> {
    crate::traces::db("matches.anonymize_seats", async move {
        sqlx::query("UPDATE match_seat SET account_id = NULL, name = ? WHERE account_id = ?")
            .bind(name)
            .bind(id(account))
            .execute(db)
            .await?;
        Ok(())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trump_reads_back_as_it_was_written() {
        // Undenufe (US-220) is written BOTTOM_UP and was read back as hearts.
        for written in [
            Trump::Clubs,
            Trump::Diamonds,
            Trump::Hearts,
            Trump::Spades,
            Trump::AllTrumps,
            Trump::NoTrumps,
            Trump::BottomUp,
        ] {
            assert_eq!(
                trump(crate::tables::messages::trump_name(written)),
                written,
                "{written:?}"
            );
        }
    }
}
