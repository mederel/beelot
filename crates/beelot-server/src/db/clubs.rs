//! The `club` and `club_member` tables (US-232): a private club with an owner, its members, and the leaderboard of the
//! matches played between them.

use sqlx::{FromRow, MySqlPool};
use time::{OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;

use super::{DbUuid, from_utc, id, utc};

/// A club's name is at most as long as a player's name.
pub const NAME_MAX: usize = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Club {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub owner: Uuid,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub account: Uuid,
    pub name: String,
    pub joined_at: OffsetDateTime,
}

/// One row of a club's leaderboard: the matches a member played against fellow members, and those they won.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardRow {
    pub name: String,
    pub matches: i64,
    pub wins: i64,
}

#[derive(FromRow)]
struct ClubRow {
    id: DbUuid,
    name: String,
    code: String,
    owner_account: DbUuid,
    created_at: PrimitiveDateTime,
}

impl From<ClubRow> for Club {
    fn from(row: ClubRow) -> Self {
        Club {
            id: row.id.0,
            name: row.name,
            code: row.code,
            owner: row.owner_account.0,
            created_at: from_utc(row.created_at),
        }
    }
}

#[derive(FromRow)]
struct MemberRow {
    account_id: DbUuid,
    display_name: String,
    joined_at: PrimitiveDateTime,
}

impl From<MemberRow> for Member {
    fn from(row: MemberRow) -> Self {
        Member {
            account: row.account_id.0,
            name: row.display_name,
            joined_at: from_utc(row.joined_at),
        }
    }
}

#[derive(FromRow)]
struct BoardRowSql {
    display_name: String,
    matches: i64,
    wins: i64,
}

/// Creates a club and seats its owner as the first member.
pub async fn create(
    pool: &MySqlPool,
    owner: Uuid,
    name: &str,
    code: &str,
    now: OffsetDateTime,
) -> sqlx::Result<Club> {
    crate::traces::db("clubs.create", async move {
        let club = Club {
            id: Uuid::new_v4(),
            name: name.to_string(),
            code: code.to_string(),
            owner,
            created_at: now,
        };
        sqlx::query(
            "INSERT INTO club (id, name, code, owner_account, created_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id(club.id))
        .bind(name)
        .bind(code)
        .bind(id(owner))
        .bind(utc(now))
        .execute(pool)
        .await?;
        sqlx::query("INSERT INTO club_member (club_id, account_id, joined_at) VALUES (?, ?, ?)")
            .bind(id(club.id))
            .bind(id(owner))
            .bind(utc(now))
            .execute(pool)
            .await?;
        Ok(club)
    })
    .await
}

pub async fn find(pool: &MySqlPool, club: Uuid) -> sqlx::Result<Option<Club>> {
    crate::traces::db("clubs.find", async move {
        let row: Option<ClubRow> = sqlx::query_as(
            "SELECT id, name, code, owner_account, created_at FROM club WHERE id = ?",
        )
        .bind(id(club))
        .fetch_optional(pool)
        .await?;
        Ok(row.map(Club::from))
    })
    .await
}

pub async fn find_by_code(pool: &MySqlPool, code: &str) -> sqlx::Result<Option<Club>> {
    crate::traces::db("clubs.find_by_code", async move {
        let row: Option<ClubRow> = sqlx::query_as(
            "SELECT id, name, code, owner_account, created_at FROM club WHERE code = ?",
        )
        .bind(code)
        .fetch_optional(pool)
        .await?;
        Ok(row.map(Club::from))
    })
    .await
}

/// The clubs the account is a member of, oldest first.
pub async fn of_account(pool: &MySqlPool, account: Uuid) -> sqlx::Result<Vec<Club>> {
    crate::traces::db("clubs.of_account", async move {
        let rows: Vec<ClubRow> = sqlx::query_as(
            "SELECT c.id, c.name, c.code, c.owner_account, c.created_at FROM club c \
         JOIN club_member cm ON cm.club_id = c.id WHERE cm.account_id = ? \
         ORDER BY c.created_at, c.id",
        )
        .bind(id(account))
        .fetch_all(pool)
        .await?;
        Ok(rows.into_iter().map(Club::from).collect())
    })
    .await
}

/// The club's members, by join order.
pub async fn members(pool: &MySqlPool, club: Uuid) -> sqlx::Result<Vec<Member>> {
    crate::traces::db("clubs.members", async move {
        let rows: Vec<MemberRow> = sqlx::query_as(
            "SELECT cm.account_id, a.display_name, cm.joined_at FROM club_member cm \
         JOIN account a ON a.id = cm.account_id WHERE cm.club_id = ? \
         ORDER BY cm.joined_at, a.display_name",
        )
        .bind(id(club))
        .fetch_all(pool)
        .await?;
        Ok(rows.into_iter().map(Member::from).collect())
    })
    .await
}

pub async fn is_member(pool: &MySqlPool, club: Uuid, account: Uuid) -> sqlx::Result<bool> {
    crate::traces::db("clubs.is_member", async move {
        let found: Option<(i32,)> =
            sqlx::query_as("SELECT 1 FROM club_member WHERE club_id = ? AND account_id = ?")
                .bind(id(club))
                .bind(id(account))
                .fetch_optional(pool)
                .await?;
        Ok(found.is_some())
    })
    .await
}

/// Adds the account to the club; joining twice changes nothing.
pub async fn join(
    pool: &MySqlPool,
    club: Uuid,
    account: Uuid,
    now: OffsetDateTime,
) -> sqlx::Result<()> {
    crate::traces::db("clubs.join", async move {
        sqlx::query(
            "INSERT IGNORE INTO club_member (club_id, account_id, joined_at) VALUES (?, ?, ?)",
        )
        .bind(id(club))
        .bind(id(account))
        .bind(utc(now))
        .execute(pool)
        .await?;
        Ok(())
    })
    .await
}

/// Removes the account from the club; true when they were a member.
pub async fn leave(pool: &MySqlPool, club: Uuid, account: Uuid) -> sqlx::Result<bool> {
    crate::traces::db("clubs.leave", async move {
        let done = sqlx::query("DELETE FROM club_member WHERE club_id = ? AND account_id = ?")
            .bind(id(club))
            .bind(id(account))
            .execute(pool)
            .await?;
        Ok(done.rows_affected() > 0)
    })
    .await
}

/// Deletes the club itself; its members go with it.
pub async fn delete(pool: &MySqlPool, club: Uuid) -> sqlx::Result<bool> {
    crate::traces::db("clubs.delete", async move {
        let done = sqlx::query("DELETE FROM club WHERE id = ?")
            .bind(id(club))
            .execute(pool)
            .await?;
        Ok(done.rows_affected() > 0)
    })
    .await
}

/// A match counts for the club when at least two of its seats are members; each member's row counts the matches they
/// played in and the ones their team won. Public so that a test can `EXPLAIN` it.
pub const LEADERBOARD_SQL: &str = "SELECT a.display_name, COUNT(DISTINCT s.match_id) AS matches, \
     CAST(SUM(CASE WHEN m.winning_team = s.team THEN 1 ELSE 0 END) AS SIGNED) AS wins \
     FROM match_seat s \
     JOIN match_record m ON m.id = s.match_id \
     JOIN account a ON a.id = s.account_id \
     JOIN club_member cm ON cm.club_id = ? AND cm.account_id = s.account_id \
     WHERE s.match_id IN (\
       SELECT ms.match_id FROM match_seat ms \
       JOIN club_member cm2 ON cm2.club_id = ? AND cm2.account_id = ms.account_id \
       GROUP BY ms.match_id HAVING COUNT(DISTINCT ms.account_id) >= 2) \
     GROUP BY s.account_id, a.display_name \
     ORDER BY wins DESC, matches DESC, a.display_name";

/// The club's leaderboard of the matches played between its members, best first.
pub async fn leaderboard(pool: &MySqlPool, club: Uuid) -> sqlx::Result<Vec<BoardRow>> {
    crate::traces::db("clubs.leaderboard", async move {
        let rows: Vec<BoardRowSql> = sqlx::query_as(LEADERBOARD_SQL)
            .bind(id(club))
            .bind(id(club))
            .fetch_all(pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| BoardRow {
                name: row.display_name,
                matches: row.matches,
                wins: row.wins,
            })
            .collect())
    })
    .await
}
