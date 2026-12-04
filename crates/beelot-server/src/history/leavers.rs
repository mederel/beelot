//! Leaving a public match has a consequence (US-231). A signed-in player whose seat a bot took over in a public match
//! between humans counts as a leaver in their history. The first leave is forgiven; from the second one within the
//! window, the player waits before joining another public table, longer with each leave. A disconnection that ends within
//! the reconnection delay is no leave: the seat is only handed to a bot after it.

use std::time::Duration;

use sqlx::MySqlPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::config::Limits;
use crate::db::leaves;

/// How long the account must still wait before joining a public table, or `None` when it may join now.
/// `leaves` are the moments the account left a match within the window.
pub fn remaining_wait(
    leaves: &[OffsetDateTime],
    now: OffsetDateTime,
    limits: &Limits,
) -> Option<Duration> {
    if leaves.len() < limits.leaves_forgiven + 1 {
        return None;
    }
    let repeats = u32::try_from(leaves.len() - limits.leaves_forgiven).unwrap_or(u32::MAX);
    let wait = limits
        .leave_wait
        .saturating_mul(repeats)
        .min(limits.leave_wait_max);
    let last = leaves.iter().max()?;
    let until = *last + wait;
    (until > now).then(|| (until - now).unsigned_abs())
}

/// The wait the account owes before joining a public table.
pub async fn wait_of(
    pool: &MySqlPool,
    account: Uuid,
    now: OffsetDateTime,
    limits: &Limits,
) -> sqlx::Result<Option<Duration>> {
    let recent = leaves::since(pool, account, now - limits.leave_window).await?;
    Ok(remaining_wait(&recent, now, limits))
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    const NOW: OffsetDateTime = datetime!(2026-12-04 12:00 UTC);

    fn ago(minutes: i64) -> OffsetDateTime {
        NOW - time::Duration::minutes(minutes)
    }

    #[test]
    fn the_first_leave_is_forgiven() {
        assert_eq!(remaining_wait(&[], NOW, &Limits::default()), None);
        assert_eq!(remaining_wait(&[ago(1)], NOW, &Limits::default()), None);
    }

    #[test]
    fn a_repeated_leaver_waits_from_the_last_leave() {
        let limits = Limits::default();
        let wait = remaining_wait(&[ago(60), ago(1)], NOW, &limits).unwrap();
        assert_eq!(wait, limits.leave_wait - Duration::from_secs(60));
        assert_eq!(remaining_wait(&[ago(60), ago(6)], NOW, &limits), None);
    }

    #[test]
    fn each_leave_lengthens_the_wait_up_to_the_cap() {
        let limits = Limits::default();
        let two = remaining_wait(&[ago(3), ago(2)], NOW, &limits).unwrap();
        let three = remaining_wait(&[ago(4), ago(3), ago(2)], NOW, &limits).unwrap();
        assert_eq!(three - two, limits.leave_wait);
        let many: Vec<_> = (1..=40).map(ago).collect();
        let capped = remaining_wait(&many, NOW, &limits).unwrap();
        assert_eq!(capped, limits.leave_wait_max - Duration::from_secs(60));
    }
}
