//! The `game_feedback` table (US-245): the answers to "was this game fun?", counted by day, game and language.

use sqlx::MySqlPool;
use time::Date;

/// Counts one answer. The row is created by the first answer of its day, game, language and kind.
pub async fn record_fun(
    pool: &MySqlPool,
    day: Date,
    variant: &str,
    language: &str,
    fun: bool,
) -> anyhow::Result<()> {
    crate::traces::db("feedback.record_fun", async move {
        sqlx::query(
            "INSERT INTO game_feedback (day, variant, language, answer, total) \
             VALUES (?, ?, ?, ?, 1) ON DUPLICATE KEY UPDATE total = total + 1",
        )
        .bind(day)
        .bind(variant)
        .bind(language)
        .bind(if fun { "yes" } else { "no" })
        .execute(pool)
        .await?;
        Ok(())
    })
    .await
}

/// The count of `answer` (`yes` or `no`) for a day, game and language; zero when nobody answered.
pub async fn total(
    pool: &MySqlPool,
    day: Date,
    variant: &str,
    language: &str,
    fun: bool,
) -> anyhow::Result<u64> {
    crate::traces::db("feedback.total", async move {
        let total: Option<u32> = sqlx::query_scalar(
            "SELECT total FROM game_feedback \
             WHERE day = ? AND variant = ? AND language = ? AND answer = ?",
        )
        .bind(day)
        .bind(variant)
        .bind(language)
        .bind(if fun { "yes" } else { "no" })
        .fetch_optional(pool)
        .await?;
        Ok(u64::from(total.unwrap_or(0)))
    })
    .await
}
