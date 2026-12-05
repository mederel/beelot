//! The `rating` and `rating_history` tables: each account's Glicko-2 rating per variant, and how it changed.

use sqlx::{FromRow, MySqlConnection, MySqlPool};
use time::{OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;

use super::{from_utc, id, utc};
use crate::rating::Glicko;
use crate::season::Season;

/// An account's rating in one variant, with the number of rated matches behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredRating {
    pub variant: String,
    pub glicko: Glicko,
    pub matches: i32,
}

/// The rating after one rated match.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryPoint {
    pub variant: String,
    pub rating: f64,
    pub rated_at: OffsetDateTime,
}

#[derive(FromRow)]
struct RatingRow {
    variant: String,
    rating: f64,
    deviation: f64,
    volatility: f64,
    matches: i32,
}

impl RatingRow {
    fn stored(self) -> StoredRating {
        StoredRating {
            variant: self.variant,
            glicko: Glicko {
                rating: self.rating,
                deviation: self.deviation,
                volatility: self.volatility,
            },
            matches: self.matches,
        }
    }
}

#[derive(FromRow)]
struct HistoryRow {
    variant: String,
    rating: f64,
    rated_at: PrimitiveDateTime,
}

pub async fn find(
    db: &mut MySqlConnection,
    account: Uuid,
    variant: &str,
) -> sqlx::Result<Option<StoredRating>> {
    crate::traces::db("ratings.find", async move {
        let row: Option<RatingRow> = sqlx::query_as(
            "SELECT variant, rating, deviation, volatility, matches FROM rating WHERE account_id = \
        ? AND variant = ?",
        )
        .bind(id(account))
        .bind(variant)
        .fetch_optional(db)
        .await?;
        Ok(row.map(RatingRow::stored))
    })
    .await
}

pub async fn save(
    db: &mut MySqlConnection,
    account: Uuid,
    stored: &StoredRating,
    match_id: Uuid,
    at: OffsetDateTime,
) -> sqlx::Result<()> {
    crate::traces::db("ratings.save", async move {
        sqlx::query(
            "INSERT INTO rating (account_id, variant, rating, deviation, volatility, matches, \
        updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?) ON DUPLICATE KEY UPDATE rating = VALUES(rating), \
         deviation = VALUES(deviation), volatility = VALUES(volatility), matches = \
         VALUES(matches), \
         updated_at = VALUES(updated_at)",
        )
        .bind(id(account))
        .bind(&stored.variant)
        .bind(stored.glicko.rating)
        .bind(stored.glicko.deviation)
        .bind(stored.glicko.volatility)
        .bind(stored.matches)
        .bind(utc(at))
        .execute(&mut *db)
        .await?;
        sqlx::query(
        "INSERT INTO rating_history (account_id, variant, match_id, rating, deviation, rated_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id(account))
    .bind(&stored.variant)
    .bind(id(match_id))
    .bind(stored.glicko.rating)
    .bind(stored.glicko.deviation)
    .bind(utc(at))
    .execute(&mut *db)
    .await?;
        Ok(())
    })
    .await
}

/// The account's ratings, one per variant it has been rated in.
pub async fn of(pool: &MySqlPool, account: Uuid) -> sqlx::Result<Vec<StoredRating>> {
    crate::traces::db("ratings.of", async move {
        let rows: Vec<RatingRow> = sqlx::query_as(
            "SELECT variant, rating, deviation, volatility, matches FROM rating WHERE account_id = \
        ? ORDER BY variant",
        )
        .bind(id(account))
        .fetch_all(pool)
        .await?;
        Ok(rows.into_iter().map(RatingRow::stored).collect())
    })
    .await
}

/// The account's rating after each rated match, oldest first.
pub async fn history(pool: &MySqlPool, account: Uuid) -> sqlx::Result<Vec<HistoryPoint>> {
    crate::traces::db("ratings.history", async move {
        let rows: Vec<HistoryRow> = sqlx::query_as(
            "SELECT variant, rating, rated_at FROM rating_history WHERE account_id = ? ORDER BY \
        rated_at, id",
        )
        .bind(id(account))
        .fetch_all(pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| HistoryPoint {
                variant: row.variant,
                rating: row.rating,
                rated_at: from_utc(row.rated_at),
            })
            .collect())
    })
    .await
}

/// Players listed on a leaderboard, and the rated matches they need to be listed.
pub const LEADERBOARD_SIZE: i64 = 50;
pub const MIN_MATCHES: i32 = 10;

#[derive(Debug, Clone, PartialEq)]
pub struct BoardEntry {
    pub name: String,
    pub rating: f64,
    pub matches: i32,
}

#[derive(FromRow)]
struct BoardRow {
    display_name: String,
    rating: f64,
    matches: i32,
}

/// The statements of the leaderboard, public so that a test can `EXPLAIN` them (US-182).
pub const TOP_SQL: &str = "SELECT a.display_name, r.rating, r.matches FROM rating r \
     JOIN account a ON a.id = r.account_id \
     WHERE r.variant = ? AND r.matches >= ? AND a.leaderboard_hidden = FALSE \
     ORDER BY r.rating DESC, r.matches DESC, a.display_name LIMIT ?";
pub const LISTED_ABOVE_SQL: &str = "SELECT COUNT(*) FROM rating r \
     JOIN account a ON a.id = r.account_id \
     WHERE r.variant = ? AND r.matches >= ? AND a.leaderboard_hidden = FALSE AND r.rating > ?";

/// The best-rated players of a variant, best first; players hidden by choice or with too few matches are left out.
pub async fn top(pool: &MySqlPool, variant: &str) -> sqlx::Result<Vec<BoardEntry>> {
    crate::traces::db("ratings.top", async move {
        let rows: Vec<BoardRow> = sqlx::query_as(TOP_SQL)
            .bind(variant)
            .bind(MIN_MATCHES)
            .bind(LEADERBOARD_SIZE)
            .fetch_all(pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| BoardEntry {
                name: row.display_name,
                rating: row.rating,
                matches: row.matches,
            })
            .collect())
    })
    .await
}

/// How many listed players of the variant have a strictly higher rating than `rating`.
pub async fn listed_above(pool: &MySqlPool, variant: &str, rating: f64) -> sqlx::Result<i64> {
    crate::traces::db("ratings.listed_above", async move {
        sqlx::query_scalar(LISTED_ABOVE_SQL)
            .bind(variant)
            .bind(MIN_MATCHES)
            .bind(rating)
            .fetch_one(pool)
            .await
    })
    .await
}

pub async fn is_hidden(pool: &MySqlPool, account: Uuid) -> sqlx::Result<bool> {
    crate::traces::db("ratings.is_hidden", async move {
        let hidden: Option<bool> =
            sqlx::query_scalar("SELECT leaderboard_hidden FROM account WHERE id = ?")
                .bind(id(account))
                .fetch_optional(pool)
                .await?;
        Ok(hidden.unwrap_or(false))
    })
    .await
}

pub async fn set_hidden(pool: &MySqlPool, account: Uuid, hidden: bool) -> sqlx::Result<()> {
    crate::traces::db("ratings.set_hidden", async move {
        sqlx::query("UPDATE account SET leaderboard_hidden = ? WHERE id = ?")
            .bind(hidden)
            .bind(id(account))
            .execute(pool)
            .await?;
        Ok(())
    })
    .await
}

/// One account's rating in one variant, if it has one.
pub async fn of_variant(
    pool: &MySqlPool,
    account: Uuid,
    variant: &str,
) -> sqlx::Result<Option<StoredRating>> {
    crate::traces::db("ratings.of_variant", async move {
        let mut connection = pool.acquire().await?;
        find(&mut connection, account, variant).await
    })
    .await
}

// Seasonal ratings (US-230): the same rating, started afresh in each season from the matches that ended in it.

/// The statements of a season's leaderboard, public so that a test can `EXPLAIN` them.
pub const SEASON_TOP_SQL: &str = "SELECT a.display_name, r.rating, r.matches FROM season_rating r \
     JOIN account a ON a.id = r.account_id \
     WHERE r.season = ? AND r.variant = ? AND r.matches >= ? AND a.leaderboard_hidden = FALSE \
     ORDER BY r.rating DESC, r.matches DESC, a.display_name LIMIT ?";
pub const SEASON_LISTED_ABOVE_SQL: &str = "SELECT COUNT(*) FROM season_rating r \
     JOIN account a ON a.id = r.account_id \
     WHERE r.season = ? AND r.variant = ? AND r.matches >= ? AND a.leaderboard_hidden = FALSE \
     AND r.rating > ?";

/// The account's rating in the season, if a match of the season has rated it.
pub async fn find_in_season(
    db: &mut MySqlConnection,
    account: Uuid,
    variant: &str,
    season: Season,
) -> sqlx::Result<Option<StoredRating>> {
    crate::traces::db("ratings.find_in_season", async move {
        let row: Option<RatingRow> = sqlx::query_as(
            "SELECT variant, rating, deviation, volatility, matches FROM season_rating \
             WHERE season = ? AND account_id = ? AND variant = ?",
        )
        .bind(season.to_string())
        .bind(id(account))
        .bind(variant)
        .fetch_optional(db)
        .await?;
        Ok(row.map(RatingRow::stored))
    })
    .await
}

pub async fn save_in_season(
    db: &mut MySqlConnection,
    account: Uuid,
    stored: &StoredRating,
    season: Season,
    at: OffsetDateTime,
) -> sqlx::Result<()> {
    crate::traces::db("ratings.save_in_season", async move {
        sqlx::query(
            "INSERT INTO season_rating (season, account_id, variant, rating, deviation, \
             volatility, matches, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
             ON DUPLICATE KEY UPDATE rating = VALUES(rating), deviation = VALUES(deviation), \
             volatility = VALUES(volatility), matches = VALUES(matches), \
             updated_at = VALUES(updated_at)",
        )
        .bind(season.to_string())
        .bind(id(account))
        .bind(&stored.variant)
        .bind(stored.glicko.rating)
        .bind(stored.glicko.deviation)
        .bind(stored.glicko.volatility)
        .bind(stored.matches)
        .bind(utc(at))
        .execute(db)
        .await?;
        Ok(())
    })
    .await
}

/// The best-rated players of a variant in a season, best first; hidden players and those with too few matches are left out.
pub async fn top_in_season(
    pool: &MySqlPool,
    variant: &str,
    season: Season,
) -> sqlx::Result<Vec<BoardEntry>> {
    crate::traces::db("ratings.top_in_season", async move {
        let rows: Vec<BoardRow> = sqlx::query_as(SEASON_TOP_SQL)
            .bind(season.to_string())
            .bind(variant)
            .bind(MIN_MATCHES)
            .bind(LEADERBOARD_SIZE)
            .fetch_all(pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| BoardEntry {
                name: row.display_name,
                rating: row.rating,
                matches: row.matches,
            })
            .collect())
    })
    .await
}

/// How many listed players of the variant have a strictly higher rating than `rating` in the season.
pub async fn listed_above_in_season(
    pool: &MySqlPool,
    variant: &str,
    season: Season,
    rating: f64,
) -> sqlx::Result<i64> {
    crate::traces::db("ratings.listed_above_in_season", async move {
        sqlx::query_scalar(SEASON_LISTED_ABOVE_SQL)
            .bind(season.to_string())
            .bind(variant)
            .bind(MIN_MATCHES)
            .bind(rating)
            .fetch_one(pool)
            .await
    })
    .await
}

/// One account's rating in one variant and season, if it has one.
pub async fn of_variant_in_season(
    pool: &MySqlPool,
    account: Uuid,
    variant: &str,
    season: Season,
) -> sqlx::Result<Option<StoredRating>> {
    crate::traces::db("ratings.of_variant_in_season", async move {
        let mut connection = pool.acquire().await?;
        find_in_season(&mut connection, account, variant, season).await
    })
    .await
}

/// The seasons in which at least one match was rated, oldest first.
pub async fn seasons(pool: &MySqlPool) -> sqlx::Result<Vec<Season>> {
    crate::traces::db("ratings.seasons", async move {
        let names: Vec<String> =
            sqlx::query_scalar("SELECT DISTINCT season FROM season_rating ORDER BY season")
                .fetch_all(pool)
                .await?;
        Ok(names
            .iter()
            .filter_map(|name| Season::parse(name))
            .collect())
    })
    .await
}
