//! MariaDB through sqlx: the pool, the embedded migrations, and one repository module per table.

pub mod accounts;
pub mod clubs;
pub mod daily;
pub mod device_links;
pub mod events;
pub mod feedback;
pub mod friends;
pub mod leaves;
pub mod match_hands;
pub mod matches;
pub mod mistakes;
pub mod passkeys;
pub mod ratings;
pub mod sessions;
pub mod shared_hands;
pub mod tables;
pub mod tournaments;

use sqlx::mysql::{
    MySql, MySqlConnectOptions, MySqlPool, MySqlPoolOptions, MySqlTypeInfo, MySqlValueRef,
};
use sqlx::types::uuid::fmt::Hyphenated;
use sqlx::{Decode, Type};
use time::{OffsetDateTime, PrimitiveDateTime, UtcOffset};
use uuid::Uuid;

use anyhow::Context as _;

use crate::config::Config;

/// The connection options of the configuration: a URL that does not parse is an error naming its variable (US-190).
pub fn options(config: &Config) -> anyhow::Result<MySqlConnectOptions> {
    let options: MySqlConnectOptions = config.database_url.parse().context(
        "BEELOT_DATABASE_URL is not a valid database URL \
             (for example mysql://localhost:3306/beelot)",
    )?;
    Ok(options
        .username(&config.database_username)
        .password(&config.database_password))
}

/// Connects to the configured database and brings its schema up to date.
pub async fn connect(config: &Config) -> anyhow::Result<MySqlPool> {
    let pool = MySqlPoolOptions::new()
        .connect_with(options(config)?)
        .await?;
    migrate(&pool).await?;
    Ok(pool)
}

/// How long [`connect_with_retry`] waits for the database before giving up.
pub const CONNECT_PATIENCE: std::time::Duration = std::time::Duration::from_secs(120);

/// [`connect`], retried every few seconds for up to `patience`: the database may be restarting, for example when an
/// upgrade of the machine's packages restarts MariaDB while the service starts. A service that gave up at the first
/// refusal would exhaust systemd's start limit and stay down.
pub async fn connect_with_retry(
    config: &Config,
    patience: std::time::Duration,
) -> anyhow::Result<MySqlPool> {
    let started = std::time::Instant::now();
    loop {
        match connect(config).await {
            Ok(pool) => return Ok(pool),
            Err(error) if started.elapsed() >= patience => return Err(error),
            Err(error) => {
                tracing::warn!(%error, "the database is not ready, retrying in 3 seconds");
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            }
        }
    }
}

/// Finishes the migrations that a stopped start left half done.
///
/// MariaDB cannot roll a schema change back, so sqlx first records a migration as unfinished, runs it, then marks it done.
/// A start that dies in between (the database restarting under an upgrade of the machine's packages, a service stopped)
/// leaves the row unfinished, and sqlx then refuses every later start with "migration N is partially applied". Each such
/// migration is run again: when it fails only because its change is already there (a duplicate column, key or table), the
/// change had landed and only the record was missing, so it is marked done. Any other failure stops the start.
async fn finish_unfinished_migrations(pool: &MySqlPool) -> anyhow::Result<()> {
    // No table yet on a new database: nothing to finish.
    let Ok(versions) = sqlx::query_scalar::<_, i64>(
        "SELECT version FROM _sqlx_migrations WHERE success = FALSE ORDER BY version",
    )
    .fetch_all(pool)
    .await
    else {
        return Ok(());
    };
    let migrator = sqlx::migrate!();
    for version in versions {
        let Some(migration) = migrator.iter().find(|m| m.version == version) else {
            continue;
        };
        tracing::warn!(
            version,
            "migration was left half done by a stopped start, running it again"
        );
        match sqlx::raw_sql(migration.sql.clone()).execute(pool).await {
            Ok(_) => {}
            // 1060 duplicate column, 1061 duplicate key, 1050 table exists.
            Err(sqlx::Error::Database(error))
                if error
                    .try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>()
                    .is_some_and(|error| matches!(error.number(), 1060 | 1061 | 1050)) =>
            {
                tracing::warn!(version, %error, "its change was already there, marking it done");
            }
            Err(error) => return Err(error.into()),
        }
        sqlx::query("UPDATE _sqlx_migrations SET success = TRUE WHERE version = ?")
            .bind(version)
            .execute(pool)
            .await?;
    }
    Ok(())
}

pub async fn migrate(pool: &MySqlPool) -> anyhow::Result<()> {
    let before = done_migrations(pool).await;
    finish_unfinished_migrations(pool).await?;
    sqlx::migrate!().run(pool).await?;
    // One line per migration that was not done when the start began (US-291).
    for _ in done_migrations(pool).await.difference(&before) {
        tracing::info!("a migration was applied");
    }
    Ok(())
}

/// The versions of the migrations recorded as done. Empty when the table is not there yet.
async fn done_migrations(pool: &MySqlPool) -> std::collections::HashSet<i64> {
    sqlx::query_scalar::<_, i64>("SELECT version FROM _sqlx_migrations WHERE success = TRUE")
        .fetch_all(pool)
        .await
        .map(|versions| versions.into_iter().collect())
        .unwrap_or_default()
}

/// Whether the database answers a trivial query.
pub async fn ping(pool: &MySqlPool) -> sqlx::Result<()> {
    crate::traces::db("db.ping", async move {
        sqlx::query("SELECT 1").execute(pool).await?;
        Ok(())
    })
    .await
}

/// The database's version, as it reports it (for the start-up line, US-289).
pub async fn version(pool: &MySqlPool) -> sqlx::Result<String> {
    crate::traces::db("db.version", async move {
        sqlx::query_scalar("SELECT VERSION()").fetch_one(pool).await
    })
    .await
}

/// A time as the database keeps it: `DATETIME(6)` in UTC.
pub fn utc(time: OffsetDateTime) -> PrimitiveDateTime {
    let time = time.to_offset(UtcOffset::UTC);
    PrimitiveDateTime::new(time.date(), time.time())
}

/// A time read back from the database.
pub fn from_utc(time: PrimitiveDateTime) -> OffsetDateTime {
    time.assume_utc()
}

/// MariaDB's `UUID` columns read and write the hyphenated text form.
pub fn id(uuid: Uuid) -> Hyphenated {
    uuid.hyphenated()
}

/// A `UUID` column as read back: MariaDB sends its text form, flagged as binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DbUuid(pub Uuid);

impl Type<MySql> for DbUuid {
    fn type_info() -> MySqlTypeInfo {
        <&[u8] as Type<MySql>>::type_info()
    }

    fn compatible(ty: &MySqlTypeInfo) -> bool {
        <&[u8] as Type<MySql>>::compatible(ty) || <&str as Type<MySql>>::compatible(ty)
    }
}

impl<'r> Decode<'r, MySql> for DbUuid {
    fn decode(value: MySqlValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let bytes = <&[u8] as Decode<MySql>>::decode(value)?;
        let uuid = match bytes.len() {
            16 => Uuid::from_slice(bytes)?,
            _ => Uuid::try_parse_ascii(bytes)?,
        };
        Ok(DbUuid(uuid))
    }
}
