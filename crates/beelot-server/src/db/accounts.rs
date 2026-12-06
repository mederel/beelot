//! The `account` table.

use sqlx::{Executor, FromRow, MySql};
use time::{OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;

use super::{DbUuid, from_utc, id, utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: Uuid,
    pub display_name: String,
    pub created_at: OffsetDateTime,
    pub last_sign_in_at: OffsetDateTime,
    /// The avatar the account chose (US-235), one of `beelot_table::seats::AVATARS`.
    pub avatar: Option<String>,
    /// The faces of the cards the account chose (US-235), one of `CARD_FACES`.
    pub card_faces: Option<String>,
}

/// The card faces the page draws (US-235).
pub const CARD_FACES: [&str; 4] = ["french", "belgian", "spanish", "swiss"];

impl Account {
    /// A new account, signed in now.
    pub fn new(id: Uuid, display_name: String, now: OffsetDateTime) -> Self {
        Self {
            id,
            display_name,
            created_at: now,
            last_sign_in_at: now,
            avatar: None,
            card_faces: None,
        }
    }
}

#[derive(FromRow)]
struct Row {
    id: DbUuid,
    display_name: String,
    created_at: PrimitiveDateTime,
    last_sign_in_at: PrimitiveDateTime,
    avatar: Option<String>,
    card_faces: Option<String>,
}

impl From<Row> for Account {
    fn from(row: Row) -> Self {
        Self {
            id: row.id.0,
            display_name: row.display_name,
            created_at: from_utc(row.created_at),
            last_sign_in_at: from_utc(row.last_sign_in_at),
            avatar: row.avatar,
            card_faces: row.card_faces,
        }
    }
}

pub async fn insert<'c>(
    db: impl Executor<'c, Database = MySql>,
    account: &Account,
) -> sqlx::Result<()> {
    crate::traces::db("accounts.insert", async move {
        sqlx::query(
        "INSERT INTO account (id, display_name, created_at, last_sign_in_at) VALUES (?, ?, ?, ?)",
    )
    .bind(id(account.id))
    .bind(&account.display_name)
    .bind(utc(account.created_at))
    .bind(utc(account.last_sign_in_at))
    .execute(db)
    .await?;
        Ok(())
    })
    .await
}

pub async fn find<'c>(
    db: impl Executor<'c, Database = MySql>,
    account: Uuid,
) -> sqlx::Result<Option<Account>> {
    crate::traces::db("accounts.find", async move {
        let row: Option<Row> = sqlx::query_as(
            "SELECT id, display_name, created_at, last_sign_in_at, avatar, card_faces \
             FROM account WHERE id = ?",
        )
        .bind(id(account))
        .fetch_optional(db)
        .await?;
        Ok(row.map(Account::from))
    })
    .await
}

/// A sign-in now: the one sign-in date kept is the latest.
pub async fn record_sign_in<'c>(
    db: impl Executor<'c, Database = MySql>,
    account: Uuid,
    now: OffsetDateTime,
) -> sqlx::Result<()> {
    crate::traces::db("accounts.record_sign_in", async move {
        sqlx::query("UPDATE account SET last_sign_in_at = ? WHERE id = ?")
            .bind(utc(now))
            .bind(id(account))
            .execute(db)
            .await?;
        Ok(())
    })
    .await
}

/// The name other players see for the account.
pub async fn rename<'c>(
    db: impl Executor<'c, Database = MySql>,
    account: Uuid,
    display_name: &str,
) -> sqlx::Result<bool> {
    crate::traces::db("accounts.rename", async move {
        let renamed = sqlx::query("UPDATE account SET display_name = ? WHERE id = ?")
            .bind(display_name)
            .bind(id(account))
            .execute(db)
            .await?;
        Ok(renamed.rows_affected() > 0)
    })
    .await
}

/// The look of the account (US-235): its avatar and the faces of its cards, each null for the default.
pub async fn set_look<'c>(
    db: impl Executor<'c, Database = MySql>,
    account: Uuid,
    avatar: Option<&str>,
    card_faces: Option<&str>,
) -> sqlx::Result<bool> {
    crate::traces::db("accounts.set_look", async move {
        let updated = sqlx::query("UPDATE account SET avatar = ?, card_faces = ? WHERE id = ?")
            .bind(avatar)
            .bind(card_faces)
            .bind(id(account))
            .execute(db)
            .await?;
        Ok(updated.rows_affected() > 0)
    })
    .await
}

/// Deletes the account; its passkey and sessions go with it, and its match seats lose it.
pub async fn delete<'c>(
    db: impl Executor<'c, Database = MySql>,
    account: Uuid,
) -> sqlx::Result<bool> {
    crate::traces::db("accounts.delete", async move {
        let deleted = sqlx::query("DELETE FROM account WHERE id = ?")
            .bind(id(account))
            .execute(db)
            .await?;
        Ok(deleted.rows_affected() > 0)
    })
    .await
}

/// The accounts whose last sign-in is at or before `cutoff`.
pub async fn inactive_since<'c>(
    db: impl Executor<'c, Database = MySql>,
    cutoff: OffsetDateTime,
) -> sqlx::Result<Vec<Uuid>> {
    crate::traces::db("accounts.inactive_since", async move {
        let due: Vec<DbUuid> =
            sqlx::query_scalar("SELECT id FROM account WHERE last_sign_in_at <= ?")
                .bind(utc(cutoff))
                .fetch_all(db)
                .await?;
        Ok(due.into_iter().map(|DbUuid(account)| account).collect())
    })
    .await
}
