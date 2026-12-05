//! The `shared_hand` table (US-234): a finished round's record, found by the hash of the link's token.

use beelot_game::bot::replay::HandRecord;
use sqlx::MySqlPool;
use time::OffsetDateTime;

use super::utc;

pub async fn insert(
    pool: &MySqlPool,
    token_hash: &str,
    record: &HandRecord,
    now: OffsetDateTime,
    expires_at: OffsetDateTime,
) -> anyhow::Result<()> {
    let text = serde_json::to_string(record)?;
    crate::traces::db("shared_hands.insert", async move {
        sqlx::query(
            "INSERT INTO shared_hand (token_hash, record, created_at, expires_at) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(token_hash)
        .bind(text)
        .bind(utc(now))
        .bind(utc(expires_at))
        .execute(pool)
        .await?;
        Ok::<(), sqlx::Error>(())
    })
    .await?;
    Ok(())
}

/// The record of a link that has not expired.
pub async fn find(
    pool: &MySqlPool,
    token_hash: &str,
    now: OffsetDateTime,
) -> anyhow::Result<Option<HandRecord>> {
    let text: Option<String> = crate::traces::db("shared_hands.find", async move {
        sqlx::query_scalar("SELECT record FROM shared_hand WHERE token_hash = ? AND expires_at > ?")
            .bind(token_hash)
            .bind(utc(now))
            .fetch_optional(pool)
            .await
    })
    .await?;
    Ok(text.map(|text| serde_json::from_str(&text)).transpose()?)
}

/// Deletes the links that expired before `now`; how many went.
pub async fn purge_expired(pool: &MySqlPool, now: OffsetDateTime) -> sqlx::Result<u64> {
    crate::traces::db("shared_hands.purge_expired", async move {
        let purged = sqlx::query("DELETE FROM shared_hand WHERE expires_at <= ?")
            .bind(utc(now))
            .execute(pool)
            .await?;
        Ok(purged.rows_affected())
    })
    .await
}
