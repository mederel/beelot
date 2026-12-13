//! The schema and the account repository, on MariaDB.

#[path = "common/db.rs"]
mod db;

use beelot_server::db::accounts::{self, Account};
use beelot_server::db::events;
use time::Duration;
use time::macros::datetime;
use uuid::Uuid;

#[tokio::test]
async fn a_migration_left_half_done_by_a_stopped_start_runs_again() {
    let pool = db::test_pool().await;
    // What a start killed between the record and the end of the migration leaves behind.
    sqlx::query("UPDATE _sqlx_migrations SET success = FALSE WHERE version = (SELECT MAX(version) FROM (SELECT version FROM _sqlx_migrations) AS m)")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("ALTER TABLE account DROP COLUMN avatar, DROP COLUMN card_faces")
        .execute(&pool)
        .await
        .unwrap();
    beelot_server::db::migrate(&pool).await.unwrap();
}

#[tokio::test]
async fn a_migration_whose_change_landed_but_was_not_recorded_is_marked_done() {
    let pool = db::test_pool().await;
    // The columns are there, as on a server whose start was stopped just before the record was finished.
    sqlx::query("UPDATE _sqlx_migrations SET success = FALSE WHERE version = (SELECT MAX(version) FROM (SELECT version FROM _sqlx_migrations) AS m)")
        .execute(&pool)
        .await
        .unwrap();
    beelot_server::db::migrate(&pool).await.unwrap();
    let unfinished: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = FALSE")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(unfinished, 0);
}

#[tokio::test]
async fn migrations_apply_and_account_round_trips() {
    let pool = db::test_pool().await;
    let created = datetime!(2026-10-24 12:00:00.123456 UTC);
    let account = Account::new(Uuid::new_v4(), "Lucky Otter".into(), created);
    accounts::insert(&pool, &account).await.unwrap();
    assert_eq!(
        accounts::find(&pool, account.id).await.unwrap(),
        Some(account.clone())
    );

    let later = created + Duration::days(2);
    accounts::record_sign_in(&pool, account.id, later)
        .await
        .unwrap();
    let found = accounts::find(&pool, account.id).await.unwrap().unwrap();
    assert_eq!(
        found.last_sign_in_at, later,
        "only the last sign-in is kept (US-129)"
    );

    let latest = later + Duration::hours(1);
    accounts::record_sign_in(&pool, account.id, latest)
        .await
        .unwrap();
    let found = accounts::find(&pool, account.id).await.unwrap().unwrap();
    assert_eq!(found.last_sign_in_at, latest);

    events::insert(
        &pool,
        "SIGN_IN",
        "SUCCESS",
        Some(account.id),
        "10.0.0.1".parse().ok(),
        latest,
    )
    .await
    .unwrap();
    let stored: Option<String> = sqlx::query_scalar("SELECT ip_token FROM security_event")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        stored,
        Some(beelot_server::privacy::tokens::ip_token(
            "10.0.0.1".parse().unwrap()
        )),
        "a security event keeps the token of the address, not the address"
    );
    assert!(accounts::delete(&pool, account.id).await.unwrap());
    assert_eq!(accounts::find(&pool, account.id).await.unwrap(), None);
    assert!(!accounts::delete(&pool, account.id).await.unwrap());
}

#[tokio::test]
async fn names_keep_their_accents() {
    let pool = db::test_pool().await;
    let account = Account::new(
        Uuid::new_v4(),
        "Chloé Brûlée".into(),
        datetime!(2026-10-24 12:00 UTC),
    );
    accounts::insert(&pool, &account).await.unwrap();
    assert_eq!(
        accounts::find(&pool, account.id)
            .await
            .unwrap()
            .unwrap()
            .display_name,
        "Chloé Brûlée"
    );
}

#[tokio::test]
async fn a_daily_attempt_is_claimed_once_scored_once_and_ranked() {
    use beelot_server::db::daily;
    use time::macros::date;

    let pool = db::test_pool().await;
    let day = date!(2026 - 11 - 13);
    let created = datetime!(2026-10-24 12:00:00 UTC);
    let (first, second) = (Uuid::new_v4(), Uuid::new_v4());
    for (account, name) in [(first, "Lucky Otter"), (second, "Calm Heron")] {
        accounts::insert(&pool, &Account::new(account, name.into(), created))
            .await
            .unwrap();
    }
    assert!(daily::claim(&pool, day, first).await.unwrap());
    assert!(
        !daily::claim(&pool, day, first).await.unwrap(),
        "one attempt a day"
    );
    assert_eq!(daily::attempt(&pool, day, first).await.unwrap(), Some(None));
    assert_eq!(daily::attempt(&pool, day, second).await.unwrap(), None);

    daily::record(&pool, day, first, 120).await.unwrap();
    daily::record(&pool, day, first, 999).await.unwrap();
    assert_eq!(
        daily::attempt(&pool, day, first).await.unwrap(),
        Some(Some(120))
    );

    assert!(daily::claim(&pool, day, second).await.unwrap());
    daily::record(&pool, day, second, 150).await.unwrap();
    let board = daily::top(&pool, day).await.unwrap();
    assert_eq!(
        board.iter().map(|entry| entry.score).collect::<Vec<_>>(),
        vec![150, 120]
    );
    assert_eq!(board[0].name, "Calm Heron");
    assert_eq!(daily::listed_above(&pool, day, 120).await.unwrap(), 1);
    assert!(
        daily::top(&pool, day.next_day().unwrap())
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn the_look_of_an_account_is_kept_and_cleared() {
    let pool = db::test_pool().await;
    let account = Account::new(
        Uuid::new_v4(),
        "Lucky Otter".into(),
        datetime!(2026-12-07 12:00:00 UTC),
    );
    accounts::insert(&pool, &account).await.unwrap();
    assert!(
        accounts::set_look(&pool, account.id, Some("owl"), Some("belgian"))
            .await
            .unwrap()
    );
    let found = accounts::find(&pool, account.id).await.unwrap().unwrap();
    assert_eq!(found.avatar.as_deref(), Some("owl"));
    assert_eq!(found.card_faces.as_deref(), Some("belgian"));
    accounts::set_look(&pool, account.id, None, None)
        .await
        .unwrap();
    let found = accounts::find(&pool, account.id).await.unwrap().unwrap();
    assert_eq!((found.avatar, found.card_faces), (None, None));
}

mod mistakes {
    use super::db;
    use beelot_game::Variant;
    use beelot_game::bot::hints::CardReason;
    use beelot_server::db::accounts::{self, Account};
    use beelot_server::db::mistakes::{self, NewCard, NewRound};
    use sqlx::MySqlPool;
    use time::OffsetDateTime;
    use time::macros::{date, datetime};
    use uuid::Uuid;

    async fn account(pool: &MySqlPool) -> Uuid {
        let account = Account::new(
            Uuid::new_v4(),
            "Lucky Otter".into(),
            datetime!(2026-10-24 12:00 UTC),
        );
        accounts::insert(pool, &account).await.unwrap();
        account.id
    }

    fn round(account: Uuid, played_at: OffsetDateTime, cards: Vec<NewCard>) -> NewRound {
        NewRound {
            account,
            variant: Variant::Classic,
            played_at,
            complete: true,
            cards,
        }
    }

    fn card(trick: u8, reason: CardReason) -> NewCard {
        NewCard {
            trick,
            position: 0,
            points_lost: 12,
            reason,
        }
    }

    const SINCE: OffsetDateTime = datetime!(2026-01-01 00:00 UTC);

    #[tokio::test]
    async fn an_empty_round_counts_as_a_round() {
        let pool = db::test_pool().await;
        let account = account(&pool).await;
        let played = datetime!(2026-12-09 10:00 UTC);
        mistakes::insert_round(&pool, &round(account, played, vec![]))
            .await
            .unwrap();
        let weeks = mistakes::weekly(&pool, account, SINCE).await.unwrap();
        assert_eq!(weeks.len(), 1);
        assert_eq!(
            (weeks[0].rounds, weeks[0].costly, weeks[0].points_lost),
            (1, 0, 0)
        );
    }

    #[tokio::test]
    async fn weeks_start_on_monday_utc() {
        let pool = db::test_pool().await;
        let account = account(&pool).await;
        // Sunday 2026-12-13 23:59 and Monday 2026-12-14 00:00.
        for played in [
            datetime!(2026-12-13 23:59 UTC),
            datetime!(2026-12-14 00:00 UTC),
        ] {
            mistakes::insert_round(
                &pool,
                &round(account, played, vec![card(0, CardReason::GivePoints)]),
            )
            .await
            .unwrap();
        }
        let weeks = mistakes::weekly(&pool, account, SINCE).await.unwrap();
        let starts: Vec<_> = weeks.iter().map(|week| week.week).collect();
        assert_eq!(starts, vec![date!(2026 - 12 - 07), date!(2026 - 12 - 14)]);
        assert!(
            weeks
                .iter()
                .all(|week| week.costly == 1 && week.points_lost == 12)
        );
    }

    #[tokio::test]
    async fn the_kinds_come_most_frequent_first() {
        let pool = db::test_pool().await;
        let account = account(&pool).await;
        let played = datetime!(2026-12-09 10:00 UTC);
        let cards = vec![
            card(0, CardReason::WinCheaply),
            card(1, CardReason::GivePoints),
            card(2, CardReason::GivePoints),
        ];
        mistakes::insert_round(&pool, &round(account, played, cards))
            .await
            .unwrap();
        let kinds = mistakes::kinds(&pool, account, SINCE).await.unwrap();
        let found: Vec<_> = kinds
            .iter()
            .map(|kind| (kind.reason.as_str(), kind.count))
            .collect();
        assert_eq!(found, vec![("GIVE_POINTS", 2), ("WIN_CHEAPLY", 1)]);
    }

    #[tokio::test]
    async fn deleting_the_account_deletes_its_rounds() {
        let pool = db::test_pool().await;
        let account = account(&pool).await;
        let played = datetime!(2026-12-09 10:00 UTC);
        mistakes::insert_round(
            &pool,
            &round(account, played, vec![card(0, CardReason::LeadTrumps)]),
        )
        .await
        .unwrap();
        sqlx::query("DELETE FROM account WHERE id = ?")
            .bind(beelot_server::db::id(account))
            .execute(&pool)
            .await
            .unwrap();
        let rounds: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mistake_round")
            .fetch_one(&pool)
            .await
            .unwrap();
        let cards: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mistake_card")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!((rounds, cards), (0, 0));
    }
}
