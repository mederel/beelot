//! The background jobs: the rate limiter's expired windows every minute, expired sessions every hour, the tournaments that are due every minute and the retention purge every night at 03:30 UTC (the tables keep
//! their own deadlines, see `tables::task`). A failed iteration is logged and the loop goes on; every
//! loop stops on the cancellation token.

use std::future::Future;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::app::AppState;
use crate::auth::sessions;
use crate::privacy::retention;

/// How often the rate limiter forgets the clients whose window has ended.
const RATE_SWEEP_EVERY: Duration = Duration::from_secs(60);

/// How often the tournaments whose start time has come are started.
const TOURNAMENT_START_EVERY: Duration = Duration::from_secs(60);

pub fn spawn_all(state: AppState, cancel: CancellationToken) -> Vec<JoinHandle<()>> {
    let expiring = state.clone();
    let sweeping = state.clone();
    let scheduling = state.clone();
    let retaining = state;
    vec![
        every(RATE_SWEEP_EVERY, cancel.clone(), move || {
            let removed = sweeping.rate_limits.sweep();
            // Every minute: info only when it removed something, debug otherwise (US-291).
            if removed > 0 {
                tracing::info!("beelot.count" = removed, "swept the expired rate windows");
            } else {
                tracing::debug!("beelot.count" = removed, "swept the expired rate windows");
            }
            std::future::ready(())
        }),
        every(Duration::from_secs(3600), cancel.clone(), move || {
            let state = expiring.clone();
            async move {
                match sessions::sweep_expired(&state.pool, state.clock.now()).await {
                    Ok(ended) if ended > 0 => {
                        tracing::info!("beelot.count" = ended, "ended the expired sessions");
                    }
                    Ok(ended) => {
                        tracing::debug!("beelot.count" = ended, "ended the expired sessions");
                    }
                    Err(error) => tracing::warn!(%error, "could not end the expired sessions"),
                }
            }
        }),
        every(TOURNAMENT_START_EVERY, cancel.clone(), move || {
            let state = scheduling.clone();
            async move {
                match crate::db::tournaments::start_due(&state.pool, state.clock.now()).await {
                    Ok(started) if started > 0 => {
                        tracing::info!(
                            "beelot.count" = started,
                            "started the tournaments that were due"
                        );
                    }
                    Ok(started) => {
                        tracing::debug!(
                            "beelot.count" = started,
                            "started the tournaments that were due"
                        );
                    }
                    Err(error) => {
                        tracing::warn!(%error, "could not start the tournaments that are due");
                    }
                }
            }
        }),
        tokio::spawn(async move {
            loop {
                let now = retaining.clock.now();
                let wait = (retention::next_run(now) - now).unsigned_abs();
                tokio::select! {
                    () = cancel.cancelled() => return,
                    () = tokio::time::sleep(wait) => retention::run(&retaining, retaining.clock.now()).await,
                }
            }
        }),
    ]
}

fn every<F, Fut>(period: Duration, cancel: CancellationToken, mut job: F) -> JoinHandle<()>
where
    F: FnMut() -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send,
{
    tokio::spawn(async move {
        let mut ticks = tokio::time::interval(period);
        ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        ticks.tick().await;
        loop {
            tokio::select! {
                () = cancel.cancelled() => return,
                _ = ticks.tick() => job().await,
            }
        }
    })
}
