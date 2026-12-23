//! The `match_hand` table (US-276): the cards of a finished match's rounds, one JSON record a round.

use crate::tables::finished::RoundHand;
use sqlx::{MySqlConnection, MySqlPool};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{id, utc};

/// Stores the rounds' cards in the order the rounds were played.
pub async fn insert(
    db: &mut MySqlConnection,
    match_id: Uuid,
    hands: &[RoundHand],
) -> sqlx::Result<()> {
    crate::traces::db("match_hands.insert", async move {
        for (index, hand) in hands.iter().enumerate() {
            let text =
                serde_json::to_string(hand).map_err(|error| sqlx::Error::Encode(error.into()))?;
            sqlx::query("INSERT INTO match_hand (match_id, round_index, record) VALUES (?, ?, ?)")
                .bind(id(match_id))
                .bind(index as i32)
                .bind(text)
                .execute(&mut *db)
                .await?;
        }
        Ok::<(), sqlx::Error>(())
    })
    .await
}

/// The cards of a match's rounds that are still kept, each with its round's number from 0.
pub async fn of_match(pool: &MySqlPool, match_id: Uuid) -> sqlx::Result<Vec<(i32, RoundHand)>> {
    let read = async move {
        let rows: Vec<(i32, String)> = sqlx::query_as(
            "SELECT round_index, record FROM match_hand WHERE match_id = ? ORDER BY round_index",
        )
        .bind(id(match_id))
        .fetch_all(pool)
        .await?;
        rows.into_iter()
            .map(|(index, text)| {
                serde_json::from_str(&text)
                    .map(|hand| (index, hand))
                    .map_err(|error| sqlx::Error::Decode(error.into()))
            })
            .collect()
    };
    crate::traces::db("match_hands.of_match", read).await
}

/// Deletes the cards of the matches that ended before `cutoff`; how many rounds went.
pub async fn purge_before(pool: &MySqlPool, cutoff: OffsetDateTime) -> sqlx::Result<u64> {
    let delete = async move {
        let purged = sqlx::query(
            "DELETE h FROM match_hand h JOIN match_record m ON m.id = h.match_id \
             WHERE m.ended_at < ?",
        )
        .bind(utc(cutoff))
        .execute(pool)
        .await?;
        Ok::<u64, sqlx::Error>(purged.rows_affected())
    };
    crate::traces::db("match_hands.purge_before", delete).await
}

/// Deletes the cards of the matches in which the account holds the last seat that is linked to an account: called before the
/// account's seats are unlinked.
pub async fn forget_last_of(db: &mut MySqlConnection, account: Uuid) -> sqlx::Result<()> {
    let delete = async move {
        sqlx::query(
            "DELETE h FROM match_hand h \
             WHERE EXISTS (SELECT 1 FROM match_seat s \
             WHERE s.match_id = h.match_id AND s.account_id = ?) \
             AND NOT EXISTS (SELECT 1 FROM match_seat o WHERE o.match_id = h.match_id \
             AND o.account_id IS NOT NULL AND o.account_id <> ?)",
        )
        .bind(id(account))
        .bind(id(account))
        .execute(db)
        .await?;
        Ok::<(), sqlx::Error>(())
    };
    crate::traces::db("match_hands.forget_last_of", delete).await
}
