//! The `device_link` table: a new device's request to join an account (US-314), keyed by the SHA-256 of its code.

use sqlx::{Executor, FromRow, MySql};
use time::{OffsetDateTime, PrimitiveDateTime};
use uuid::Uuid;

use super::{DbUuid, from_utc, id, utc};

pub type Hash = [u8; 32];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredLink {
    pub secret_hash: Hash,
    pub expires_at: OffsetDateTime,
    pub account_id: Option<Uuid>,
}

#[derive(FromRow)]
struct Row {
    secret_hash: Vec<u8>,
    expires_at: PrimitiveDateTime,
    account_id: Option<DbUuid>,
}

impl From<Row> for StoredLink {
    fn from(row: Row) -> Self {
        Self {
            secret_hash: row.secret_hash.try_into().unwrap_or([0; 32]),
            expires_at: from_utc(row.expires_at),
            account_id: row.account_id.map(|account| account.0),
        }
    }
}

pub async fn insert<'c>(
    db: impl Executor<'c, Database = MySql>,
    code_hash: &Hash,
    secret_hash: &Hash,
    created_at: OffsetDateTime,
    expires_at: OffsetDateTime,
) -> sqlx::Result<()> {
    crate::traces::db("device_links.insert", async move {
        sqlx::query(
            "INSERT INTO device_link (code_hash, secret_hash, created_at, expires_at) \
    VALUES (?, ?, ?, ?)",
        )
        .bind(&code_hash[..])
        .bind(&secret_hash[..])
        .bind(utc(created_at))
        .bind(utc(expires_at))
        .execute(db)
        .await?;
        Ok(())
    })
    .await
}

pub async fn find_by_code<'c>(
    db: impl Executor<'c, Database = MySql>,
    code_hash: &Hash,
) -> sqlx::Result<Option<StoredLink>> {
    crate::traces::db("device_links.find_by_code", async move {
        let row: Option<Row> = sqlx::query_as(
            "SELECT secret_hash, expires_at, account_id FROM device_link WHERE code_hash = ?",
        )
        .bind(&code_hash[..])
        .fetch_optional(db)
        .await?;
        Ok(row.map(StoredLink::from))
    })
    .await
}

pub async fn find_by_secret<'c>(
    db: impl Executor<'c, Database = MySql>,
    secret_hash: &Hash,
) -> sqlx::Result<Option<StoredLink>> {
    crate::traces::db("device_links.find_by_secret", async move {
        let row: Option<Row> = sqlx::query_as(
            "SELECT secret_hash, expires_at, account_id FROM device_link WHERE secret_hash = ?",
        )
        .bind(&secret_hash[..])
        .fetch_optional(db)
        .await?;
        Ok(row.map(StoredLink::from))
    })
    .await
}

/// Records the approving account. Approves only a link not yet approved; false when it was.
pub async fn approve<'c>(
    db: impl Executor<'c, Database = MySql>,
    code_hash: &Hash,
    account: Uuid,
) -> sqlx::Result<bool> {
    crate::traces::db("device_links.approve", async move {
        let done = sqlx::query(
            "UPDATE device_link SET account_id = ? WHERE code_hash = ? AND account_id IS NULL",
        )
        .bind(id(account))
        .bind(&code_hash[..])
        .execute(db)
        .await?;
        Ok(done.rows_affected() > 0)
    })
    .await
}

/// Removes the link; false when it was already gone (collected once).
pub async fn delete<'c>(
    db: impl Executor<'c, Database = MySql>,
    secret_hash: &Hash,
) -> sqlx::Result<bool> {
    crate::traces::db("device_links.delete", async move {
        let done = sqlx::query("DELETE FROM device_link WHERE secret_hash = ?")
            .bind(&secret_hash[..])
            .execute(db)
            .await?;
        Ok(done.rows_affected() > 0)
    })
    .await
}

/// Removes the links past their expiry.
pub async fn delete_expired<'c>(
    db: impl Executor<'c, Database = MySql>,
    now: OffsetDateTime,
) -> sqlx::Result<u64> {
    crate::traces::db("device_links.delete_expired", async move {
        let done = sqlx::query("DELETE FROM device_link WHERE expires_at <= ?")
            .bind(utc(now))
            .execute(db)
            .await?;
        Ok(done.rows_affected())
    })
    .await
}
