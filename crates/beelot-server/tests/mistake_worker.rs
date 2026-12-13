//! The background analysis of finished solo rounds (US-243): the queue never waits, the worker stores each round.

#[path = "common/db.rs"]
mod db;

use std::time::Duration;

use beelot_game::board::SeatCard;
use beelot_game::card::{Card, Direction, Trump, Variant};
use beelot_game::rng::{SplitMix64, shuffle};
use beelot_game::rules;
use beelot_server::db::accounts::{self, Account};
use beelot_server::db::mistakes;
use beelot_server::mistakes::MistakeQueue;
use beelot_table::ReviewInput;
use sqlx::MySqlPool;
use time::macros::datetime;
use uuid::Uuid;

/// A whole round where every seat plays its first legal card.
fn round() -> ReviewInput {
    let trump = Trump::Hearts;
    let mut deck = Card::deck();
    shuffle(&mut deck, &mut SplitMix64::new(7));
    let mut hands: [Vec<Card>; 4] =
        std::array::from_fn(|seat| deck[seat * 8..seat * 8 + 8].to_vec());
    let mut leader = 1;
    let mut tricks = Vec::new();
    for _ in 0..8 {
        let mut current: Vec<SeatCard> = Vec::new();
        for offset in 0..4 {
            let seat = (leader + offset) % 4;
            let table: Vec<Card> = current.iter().map(|played| played.card).collect();
            let card = rules::legal_cards(&hands[seat], &table, trump)[0];
            hands[seat].retain(|&held| held != card);
            current.push(SeatCard { seat, card });
        }
        let cards: Vec<Card> = current.iter().map(|played| played.card).collect();
        leader = current[rules::winning_index(&cards, trump)].seat;
        tricks.push(current);
    }
    ReviewInput {
        tricks,
        trump,
        seat: 0,
        variant: Variant::Classic,
        declarer: 0,
        direction: Direction::Clockwise,
        mistakes: Vec::new(),
    }
}

async fn account(pool: &MySqlPool) -> Uuid {
    let account = Account::new(
        Uuid::new_v4(),
        "Lucky Otter".into(),
        datetime!(2026-10-24 12:00 UTC),
    );
    accounts::insert(pool, &account).await.unwrap();
    account.id
}

async fn rounds_stored(pool: &MySqlPool, account: Uuid) -> usize {
    let since = datetime!(2026-01-01 00:00 UTC);
    let weeks = mistakes::weekly(pool, account, since).await.unwrap();
    weeks.iter().map(|week| week.rounds as usize).sum()
}

async fn wait_for_rounds(pool: &MySqlPool, account: Uuid, wanted: usize) {
    for _ in 0..200 {
        if rounds_stored(pool, account).await == wanted {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{wanted} rounds were not stored");
}

#[tokio::test]
async fn a_full_queue_drops_the_round_without_waiting() {
    let pool = MySqlPool::connect_lazy("mysql://nobody@127.0.0.1:1/none").unwrap();
    // No permit at all: the worker takes a round and holds it, so the queue fills.
    let queue = MistakeQueue::spawn_with(pool, 0, Duration::from_secs(4), 1);
    let at = datetime!(2026-12-09 10:00 UTC);
    let account = Uuid::new_v4();
    let started = std::time::Instant::now();
    let answers: Vec<bool> = (0..5).map(|_| queue.offer(account, round(), at)).collect();
    assert!(started.elapsed() < Duration::from_secs(1), "offer waited");
    assert!(answers.contains(&false), "{answers:?}");
    assert!(answers[0], "the first round is accepted");
}

#[tokio::test]
async fn an_analysed_round_is_stored_with_its_costly_cards_counted() {
    let pool = db::test_pool().await;
    let account = account(&pool).await;
    let queue = MistakeQueue::spawn_with(pool.clone(), 1, Duration::from_secs(120), 32);
    assert!(queue.offer(account, round(), datetime!(2026-12-09 10:00 UTC)));
    wait_for_rounds(&pool, account, 1).await;
    let (costly, cards): (i64, i64) = sqlx::query_as(
        "SELECT CAST(r.costly_count AS SIGNED), (SELECT COUNT(*) FROM mistake_card c WHERE c.round_id = r.id) \
         FROM mistake_round r",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(costly, cards);
}

#[tokio::test]
async fn a_round_cut_by_the_budget_is_stored_incomplete() {
    let pool = db::test_pool().await;
    let account = account(&pool).await;
    let queue = MistakeQueue::spawn_with(pool.clone(), 1, Duration::ZERO, 32);
    assert!(queue.offer(account, round(), datetime!(2026-12-09 10:00 UTC)));
    wait_for_rounds(&pool, account, 1).await;
    let complete: bool = sqlx::query_scalar("SELECT complete FROM mistake_round")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!complete);
    let weeks = mistakes::weekly(&pool, account, datetime!(2026-01-01 00:00 UTC))
        .await
        .unwrap();
    assert_eq!(weeks[0].rounds, 1, "an incomplete round still counts");
}
