//! The `mistake_round` and `mistake_card` tables (US-243): the costly cards of the rounds a signed-in player played alone,
//! and the aggregates the statistics and the data export read.

use beelot_game::Variant;
use beelot_game::bot::hints::CardReason;
use sqlx::MySqlPool;
use time::{Date, OffsetDateTime};
use uuid::Uuid;

use super::matches::variant_code;
use super::{from_utc, id, utc};

/// A costly card of an analysed round.
#[derive(Debug, Clone, Copy)]
pub struct NewCard {
    pub trick: u8,
    pub position: u8,
    pub points_lost: i32,
    pub reason: CardReason,
}

/// An analysed round, with or without costly cards.
#[derive(Debug, Clone)]
pub struct NewRound {
    pub account: Uuid,
    pub variant: Variant,
    pub played_at: OffsetDateTime,
    /// False when the time budget ran out before every card was examined.
    pub complete: bool,
    pub cards: Vec<NewCard>,
}

/// The code the client translates, as the hints send it.
pub fn reason_code(reason: CardReason) -> String {
    serde_json::to_value(reason)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Keeps the round and its cards together or not at all.
pub async fn insert_round(pool: &MySqlPool, round: &NewRound) -> anyhow::Result<()> {
    crate::traces::db("mistakes.insert_round", async move {
        let mut tx = pool.begin().await?;
        let inserted = sqlx::query(
            "INSERT INTO mistake_round (account_id, variant, played_at, complete, costly_count) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id(round.account))
        .bind(variant_code(round.variant))
        .bind(utc(round.played_at))
        .bind(round.complete)
        .bind(round.cards.len() as i32)
        .execute(&mut *tx)
        .await?;
        let round_id = inserted.last_insert_id();
        for card in &round.cards {
            sqlx::query(
                "INSERT INTO mistake_card (round_id, trick, position, points_lost, reason) \
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(round_id)
            .bind(card.trick)
            .bind(card.position)
            .bind(card.points_lost)
            .bind(reason_code(card.reason))
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await
    })
    .await?;
    Ok(())
}

/// A week (from its Monday, in UTC) of analysed rounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekRow {
    pub week: Date,
    pub rounds: i64,
    pub costly: i64,
    pub points_lost: i64,
}

/// The weeks with analysed rounds since `since`, oldest first.
pub async fn weekly(
    pool: &MySqlPool,
    account: Uuid,
    since: OffsetDateTime,
) -> anyhow::Result<Vec<WeekRow>> {
    let rows: Vec<(Date, i64, i64, i64)> = crate::traces::db("mistakes.weekly", async move {
        sqlx::query_as(
            "SELECT DATE_SUB(DATE(r.played_at), INTERVAL WEEKDAY(r.played_at) DAY) AS week, \
                    COUNT(*), \
                    CAST(COALESCE(SUM(r.costly_count), 0) AS SIGNED), \
                    CAST(COALESCE(SUM(p.lost), 0) AS SIGNED) \
             FROM mistake_round r \
             LEFT JOIN (SELECT round_id, SUM(points_lost) AS lost FROM mistake_card \
                        GROUP BY round_id) p ON p.round_id = r.id \
             WHERE r.account_id = ? AND r.played_at >= ? \
             GROUP BY week ORDER BY week",
        )
        .bind(id(account))
        .bind(utc(since))
        .fetch_all(pool)
        .await
    })
    .await?;
    Ok(rows
        .into_iter()
        .map(|(week, rounds, costly, points_lost)| WeekRow {
            week,
            rounds,
            costly,
            points_lost,
        })
        .collect())
}

/// How many analysed rounds since `since` had their time budget run out.
pub async fn partial_rounds(
    pool: &MySqlPool,
    account: Uuid,
    since: OffsetDateTime,
) -> anyhow::Result<i64> {
    let count = crate::traces::db("mistakes.partial_rounds", async move {
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM mistake_round \
             WHERE account_id = ? AND played_at >= ? AND NOT complete",
        )
        .bind(id(account))
        .bind(utc(since))
        .fetch_one(pool)
        .await
    })
    .await?;
    Ok(count)
}

/// How often a kind of mistake (a hint reason's code) happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindRow {
    pub reason: String,
    pub count: i64,
}

/// The kinds since `since`, the most frequent first.
pub async fn kinds(
    pool: &MySqlPool,
    account: Uuid,
    since: OffsetDateTime,
) -> anyhow::Result<Vec<KindRow>> {
    let rows: Vec<(String, i64)> = crate::traces::db("mistakes.kinds", async move {
        sqlx::query_as(
            "SELECT c.reason, COUNT(*) AS n \
             FROM mistake_card c JOIN mistake_round r ON r.id = c.round_id \
             WHERE r.account_id = ? AND r.played_at >= ? \
             GROUP BY c.reason ORDER BY n DESC, c.reason",
        )
        .bind(id(account))
        .bind(utc(since))
        .fetch_all(pool)
        .await
    })
    .await?;
    Ok(rows
        .into_iter()
        .map(|(reason, count)| KindRow { reason, count })
        .collect())
}

/// A stored costly card, for the data export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCard {
    pub trick: i32,
    pub position: i32,
    pub points_lost: i32,
    pub reason: String,
}

/// A stored round, for the data export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRound {
    pub played_at: OffsetDateTime,
    pub variant: String,
    pub complete: bool,
    pub cards: Vec<StoredCard>,
}

/// Every analysed round of the account, newest first, with its cards in play order.
pub async fn rounds_of(pool: &MySqlPool, account: Uuid) -> anyhow::Result<Vec<StoredRound>> {
    type Row = (
        i64,
        time::PrimitiveDateTime,
        String,
        bool,
        Option<i32>,
        Option<i32>,
        Option<i32>,
        Option<String>,
    );
    let rows: Vec<Row> = crate::traces::db("mistakes.rounds_of", async move {
        sqlx::query_as(
            "SELECT r.id, r.played_at, r.variant, r.complete, \
                    CAST(c.trick AS SIGNED), CAST(c.position AS SIGNED), c.points_lost, c.reason \
             FROM mistake_round r LEFT JOIN mistake_card c ON c.round_id = r.id \
             WHERE r.account_id = ? ORDER BY r.played_at DESC, r.id DESC, c.trick, c.position",
        )
        .bind(id(account))
        .fetch_all(pool)
        .await
    })
    .await?;
    let mut rounds: Vec<(i64, StoredRound)> = Vec::new();
    for (round_id, played_at, variant, complete, trick, position, points_lost, reason) in rows {
        if rounds.last().is_none_or(|(last, _)| *last != round_id) {
            rounds.push((
                round_id,
                StoredRound {
                    played_at: from_utc(played_at),
                    variant,
                    complete,
                    cards: Vec::new(),
                },
            ));
        }
        if let (Some(trick), Some(position), Some(points_lost), Some(reason), Some((_, round))) =
            (trick, position, points_lost, reason, rounds.last_mut())
        {
            round.cards.push(StoredCard {
                trick,
                position,
                points_lost,
                reason,
            });
        }
    }
    Ok(rounds.into_iter().map(|(_, round)| round).collect())
}
