//! The retention periods of the privacy policy, enforced every night at 03:30 UTC: security events are kept 12
//! months, and accounts 3 years after their last sign-in. Each account is deleted on its own, through the deletion
//! path, so one failure leaves the others unaffected.

use time::{Duration, OffsetDateTime, Time};

use crate::app::AppState;
use crate::db::{accounts, events};
use crate::privacy::deletion;

pub const EVENT_RETENTION: Duration = Duration::days(365);
pub const ACCOUNT_RETENTION_YEARS: i32 = 3;
/// The cards of a finished match are kept this long, to replay it (US-276); its score sheet stays.
pub const HAND_RETENTION: Duration = Duration::days(90);
/// A saved table is deleted this long after its last activity (US-169).
pub const TABLE_RETENTION: Duration = Duration::hours(2);
const RUNS_AT: Time = match Time::from_hms(3, 30, 0) {
    Ok(time) => time,
    Err(_) => panic!("a valid time"),
};

/// The same instant `years` earlier; February 29th becomes February 28th.
fn years_before(now: OffsetDateTime, years: i32) -> OffsetDateTime {
    let year = now.year() - years;
    now.replace_year(year)
        .or_else(|_| now.replace_day(28).and_then(|day| day.replace_year(year)))
        .unwrap_or(now - Duration::days(365 * i64::from(years)))
}

/// The next 03:30 UTC strictly after `now`.
pub fn next_run(now: OffsetDateTime) -> OffsetDateTime {
    let today = now.replace_time(RUNS_AT);
    if today > now {
        today
    } else {
        today + Duration::days(1)
    }
}

pub async fn run(state: &AppState, now: OffsetDateTime) {
    match events::purge_before(&state.pool, now - EVENT_RETENTION).await {
        Ok(purged) => {
            tracing::info!(
                "beelot.count" = purged,
                "purged security events older than 12 months"
            );
        }
        Err(error) => tracing::warn!(%error, "could not purge the old security events"),
    }
    match crate::db::tables::purge(&state.pool, now - TABLE_RETENTION).await {
        Ok(purged) => {
            tracing::info!(
                "beelot.count" = purged,
                "purged saved tables idle for 2 hours"
            );
        }
        Err(error) => tracing::warn!(%error, "could not purge the saved tables"),
    }
    match crate::db::shared_hands::purge_expired(&state.pool, now).await {
        Ok(purged) => tracing::info!("beelot.count" = purged, "purged expired shared hands"),
        Err(error) => tracing::warn!(%error, "could not purge the expired shared hands"),
    }
    match crate::db::match_hands::purge_before(&state.pool, now - HAND_RETENTION).await {
        Ok(purged) => tracing::info!("beelot.count" = purged, "purged the cards of old matches"),
        Err(error) => tracing::warn!(%error, "could not purge the cards of old matches"),
    }
    let due =
        match accounts::inactive_since(&state.pool, years_before(now, ACCOUNT_RETENTION_YEARS))
            .await
        {
            Ok(due) => due,
            Err(error) => {
                tracing::warn!(%error, "could not find the inactive accounts");
                return;
            }
        };
    let count = due.len();
    for account in due {
        if let Err(error) = deletion::delete(state, account, None).await {
            tracing::warn!(%error, %account, "could not delete an inactive account");
        }
    }
    tracing::info!(
        "beelot.count" = count,
        "deleted accounts inactive for 3 years"
    );
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    #[test]
    fn three_years_before_is_calendar_years() {
        assert_eq!(
            years_before(datetime!(2026-10-24 12:00 UTC), 3),
            datetime!(2023-10-24 12:00 UTC)
        );
        assert_eq!(
            years_before(datetime!(2028-02-29 12:00 UTC), 3),
            datetime!(2025-02-28 12:00 UTC)
        );
    }
}
