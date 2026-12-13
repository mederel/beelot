//! The background analysis of finished solo rounds (US-243). A table offers the round that just ended; one worker solves
//! it within the same time budget as the review and keeps its costly cards, so the player's progress covers every round
//! and not only the ones they opened the review for. Offering never waits: a full queue drops the round.

use std::sync::Arc;
use std::time::Duration;

use beelot_game::bot::review::costly_cards;
use beelot_table::ReviewInput;
use sqlx::MySqlPool;
use time::OffsetDateTime;
use tokio::sync::{Semaphore, mpsc};
use uuid::Uuid;

use crate::db::mistakes::{self, NewCard, NewRound};

/// The time the analysis of a round may take; the cards not examined by then are left out.
pub const ANALYSIS_BUDGET: Duration = Duration::from_secs(4);

/// The rounds waiting for their turn.
pub const QUEUE_SIZE: usize = 32;

struct Job {
    account: Uuid,
    input: ReviewInput,
    at: OffsetDateTime,
}

/// Where the tables offer their finished rounds.
#[derive(Clone)]
pub struct MistakeQueue {
    sender: mpsc::Sender<Job>,
}

impl MistakeQueue {
    /// Starts the worker: at most `solves` rounds are solved at once, apart from the hints and the review's analysis.
    /// The worker ends when the last queue handle is dropped.
    pub fn spawn(pool: MySqlPool, solves: usize) -> Self {
        Self::spawn_with(pool, solves, ANALYSIS_BUDGET, QUEUE_SIZE)
    }

    pub fn spawn_with(pool: MySqlPool, solves: usize, budget: Duration, capacity: usize) -> Self {
        let (sender, mut inbox) = mpsc::channel::<Job>(capacity);
        let gate = Arc::new(Semaphore::new(solves));
        tokio::spawn(async move {
            while let Some(job) = inbox.recv().await {
                let Ok(permit) = gate.clone().acquire_owned().await else {
                    return;
                };
                let pool = pool.clone();
                tokio::spawn(async move {
                    if let Err(error) = analyse_and_keep(&pool, job, budget).await {
                        tracing::warn!(%error, "a round's costly cards could not be kept");
                    }
                    drop(permit);
                });
            }
        });
        Self { sender }
    }

    /// Offers a finished round; false when the queue is full and the round is dropped. Never waits.
    pub fn offer(&self, account: Uuid, input: ReviewInput, at: OffsetDateTime) -> bool {
        match self.sender.try_send(Job { account, input, at }) {
            Ok(()) => true,
            Err(_) => {
                tracing::warn!("a finished round was not analysed: the queue is full");
                false
            }
        }
    }
}

async fn analyse_and_keep(pool: &MySqlPool, job: Job, budget: Duration) -> anyhow::Result<()> {
    let Job { account, input, at } = job;
    let variant = input.variant;
    let found = tokio::task::spawn_blocking(move || {
        costly_cards(
            &input.tricks,
            input.trump,
            input.seat,
            budget,
            input.direction,
            input.variant,
            input.declarer,
        )
    })
    .await?;
    let cards = found
        .costly
        .iter()
        .map(|card| NewCard {
            trick: card.trick as u8,
            position: card.position as u8,
            points_lost: card.points_lost,
            reason: card.reason,
        })
        .collect();
    mistakes::insert_round(
        pool,
        &NewRound {
            account,
            variant,
            played_at: at,
            complete: found.complete,
            cards,
        },
    )
    .await
}
