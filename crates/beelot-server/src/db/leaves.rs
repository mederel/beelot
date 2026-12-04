//! The `public_leave` table: the public matches a signed-in player walked out of (US-231).

use sqlx::MySqlPool;
use time::{OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;

use super::{from_utc, id, utc};

/// Records that the account left the match; a leave already recorded stays as it is.
pub async fn record(
    pool: &MySqlPool,
    account: Uuid,
    match_id: Uuid,
    at: OffsetDateTime,
) -> sqlx::Result<()> {
    crate::traces::db("leaves.record", async move {
        sqlx::query(
            "INSERT IGNORE INTO public_leave (account_id, match_id, left_at) VALUES (?, ?, ?)",
        )
        .bind(id(account))
        .bind(id(match_id))
        .bind(utc(at))
        .execute(pool)
        .await?;
        Ok(())
    })
    .await
}

/// When the account left a public match since `since`, oldest first.
pub async fn since(
    pool: &MySqlPool,
    account: Uuid,
    since: OffsetDateTime,
) -> sqlx::Result<Vec<OffsetDateTime>> {
    crate::traces::db("leaves.since", async move {
        let rows: Vec<(PrimitiveDateTime,)> = sqlx::query_as(
            "SELECT left_at FROM public_leave \
             WHERE account_id = ? AND left_at > ? ORDER BY left_at",
        )
        .bind(id(account))
        .bind(utc(since))
        .fetch_all(pool)
        .await?;
        Ok(rows.into_iter().map(|(at,)| from_utc(at)).collect())
    })
    .await
}

/// How many public matches the account has left, ever.
pub async fn count(pool: &MySqlPool, account: Uuid) -> sqlx::Result<i64> {
    crate::traces::db("leaves.count", async move {
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM public_leave WHERE account_id = ?")
                .bind(id(account))
                .fetch_one(pool)
                .await?;
        Ok(count)
    })
    .await
}
