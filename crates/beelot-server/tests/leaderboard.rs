//! The leaderboard, on MariaDB (US-182): its index, its cache of the top and the exact rank of the player.

mod common;
#[path = "common/db.rs"]
mod db;

use axum::body::Body;
use axum::http::{Request, header};
use beelot_server::app::router;
use beelot_server::auth::sessions;
use beelot_server::clock::Clock;
use beelot_server::config::Config;
use beelot_server::db::accounts::{self, Account};
use beelot_server::db::ratings::{self, MIN_MATCHES};
use common::{body_json, state_with};
use serde_json::Value;
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn rated(pool: &MySqlPool, name: &str, rating: f64, matches: i32) -> Uuid {
    let account = Account::new(Uuid::new_v4(), name.into(), time::OffsetDateTime::now_utc());
    accounts::insert(pool, &account).await.unwrap();
    sqlx::query(
        "INSERT INTO rating (account_id, variant, rating, deviation, volatility, matches, updated_at) \
         VALUES (?, 'CLASSIC', ?, 100, 0.06, ?, NOW(6))",
    )
    .bind(account.id.hyphenated().to_string())
    .bind(rating)
    .bind(matches)
    .execute(pool)
    .await
    .unwrap();
    account.id
}

/// The `key` column of each row of `EXPLAIN` of a statement of the leaderboard.
async fn keys(pool: &MySqlPool, explained: &str) -> Vec<Option<String>> {
    use sqlx::Row;
    let sql = format!("EXPLAIN {explained}");
    let mut query = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind("CLASSIC")
        .bind(MIN_MATCHES);
    query = if explained.contains("LIMIT") {
        query.bind(50_i64)
    } else {
        query.bind(1500.0_f64)
    };
    let rows = query.fetch_all(pool).await.unwrap();
    rows.iter().map(|row| row.get("key")).collect()
}

#[tokio::test]
async fn both_queries_use_the_leaderboard_index() {
    let pool = db::test_pool().await;
    for index in 0..300 {
        rated(
            &pool,
            &format!("Player {index}"),
            1000.0 + f64::from(index),
            12,
        )
        .await;
    }
    sqlx::query(sqlx::AssertSqlSafe("ANALYZE TABLE rating".to_string()))
        .fetch_all(&pool)
        .await
        .unwrap();
    for statement in [ratings::TOP_SQL, ratings::LISTED_ABOVE_SQL] {
        let used = keys(&pool, statement).await;
        println!("EXPLAIN {statement}\n{used:?}");
        assert!(
            used.iter().flatten().any(|key| key == "rating_board_idx"),
            "{statement} does not use the index: {used:?}"
        );
    }
}

async fn board(app: &axum::Router, session: Option<&str>) -> Value {
    let mut request = Request::get("/api/leaderboard?variant=CLASSIC");
    if let Some(session) = session {
        request = request.header(header::COOKIE, format!("BEELOT_SESSION={session}"));
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    body_json(response).await
}

#[tokio::test]
async fn the_top_is_read_once_and_the_players_own_rank_stays_exact() {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let state = state.with_pool(pool.clone());
    let app = router(state.clone());
    rated(&pool, "Ana", 1600.0, 20).await;
    let me = rated(&pool, "Me", 1500.0, 20).await;
    let session = sessions::start(&pool, me, clock.now()).await.unwrap();

    let first = board(&app, Some(&session)).await;
    assert_eq!(first["rows"].as_array().unwrap().len(), 2);
    assert_eq!(first["mine"]["rank"], 2);

    rated(&pool, "Ben", 1700.0, 20).await;
    let second = board(&app, Some(&session)).await;
    assert_eq!(
        second["rows"], first["rows"],
        "the top is served from the cache, not read again"
    );
    assert_eq!(second["mine"]["rank"], 3, "the player's own rank is exact");

    state.leaderboards.invalidate("CLASSIC");
    let third = board(&app, Some(&session)).await;
    assert_eq!(third["rows"].as_array().unwrap().len(), 3);
}

// Seasons (US-230).

use beelot_game::{Team, Variant};
use beelot_server::db::matches::{StoredMatch, StoredSeat};
use beelot_server::history::rated;
use beelot_server::season::Season;
use beelot_server::tables::finished::Mode;
use time::OffsetDateTime;
use time::macros::datetime;

async fn account(pool: &MySqlPool, name: &str) -> Uuid {
    let account = Account::new(Uuid::new_v4(), name.into(), OffsetDateTime::now_utc());
    accounts::insert(pool, &account).await.unwrap();
    account.id
}

/// A public match between four humans, won by North-South, that ended at `ended_at`.
fn public_match(players: [Uuid; 4], ended_at: OffsetDateTime) -> StoredMatch {
    StoredMatch {
        id: Uuid::new_v4(),
        ended_at,
        mode: Mode::Public,
        variant: Variant::Classic,
        difficulty: None,
        north_south_score: 1000,
        east_west_score: 800,
        winning_team: Some(Team::NorthSouth),
        announcements: false,
        all_trumps: false,
        target: 1000,
        seats: players
            .iter()
            .enumerate()
            .map(|(position, account)| StoredSeat {
                account: Some(*account),
                name: format!("P{position}"),
                team: Some(Team::of(position)),
                bot: false,
                score: None,
                place: None,
            })
            .collect(),
        rounds: Vec::new(),
    }
}

async fn apply(pool: &MySqlPool, stored: &StoredMatch) {
    let mut connection = pool.acquire().await.unwrap();
    rated::apply(&mut connection, stored).await.unwrap();
}

async fn in_season(pool: &MySqlPool, account: Uuid, season: Season) -> Option<(f64, i32)> {
    let mut connection = pool.acquire().await.unwrap();
    ratings::find_in_season(&mut connection, account, "CLASSIC", season)
        .await
        .unwrap()
        .map(|stored| (stored.glicko.rating, stored.matches))
}

#[tokio::test]
async fn a_match_counts_for_the_season_in_which_it_ended() {
    let pool = db::test_pool().await;
    let players = [
        account(&pool, "A").await,
        account(&pool, "B").await,
        account(&pool, "C").await,
        account(&pool, "D").await,
    ];
    let last_second = datetime!(2026-09-30 23:59:59 UTC);
    let first_second = datetime!(2026-10-01 00:00:00 UTC);
    apply(&pool, &public_match(players, last_second)).await;
    apply(&pool, &public_match(players, first_second)).await;

    let (autumn, summer) = (Season::of(first_second), Season::of(last_second));
    assert_eq!(autumn.to_string(), "2026-Q4");
    assert_eq!(summer.to_string(), "2026-Q3");
    let (summer_rating, summer_matches) = in_season(&pool, players[0], summer).await.unwrap();
    let (autumn_rating, autumn_matches) = in_season(&pool, players[0], autumn).await.unwrap();
    assert_eq!(
        (summer_matches, autumn_matches),
        (1, 1),
        "each match counts once, in its own season"
    );
    assert!(
        (summer_rating - autumn_rating).abs() < 1e-9,
        "a season starts afresh: the second match is the first of its season, not a continuation"
    );
    let all_time = ratings::of_variant(&pool, players[0], "CLASSIC")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(all_time.matches, 2, "the all-time rating keeps both");
    assert!(
        all_time.glicko.rating > autumn_rating,
        "and it carries the first win over"
    );
    let loser = in_season(&pool, players[1], autumn).await.unwrap();
    assert_eq!(loser.1, 1);
    assert!(loser.0 < 1500.0);
}

#[tokio::test]
async fn a_season_is_ranked_on_its_own_matches_and_the_past_ones_are_listed() {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let app = router(state.with_pool(pool.clone()));
    let now = Season::of(clock.now());
    let past = Season::parse("2020-Q1").unwrap();
    let ana = rated(&pool, "Ana", 1600.0, 20).await;
    let ben = rated(&pool, "Ben", 1500.0, 20).await;
    for (season, account, rating) in [(now, ana, 1400.0), (now, ben, 1550.0), (past, ana, 1700.0)] {
        sqlx::query(
            "INSERT INTO season_rating (season, account_id, variant, rating, deviation, volatility, matches, \
             updated_at) VALUES (?, ?, 'CLASSIC', ?, 100, 0.06, 20, NOW(6))",
        )
        .bind(season.to_string())
        .bind(account.hyphenated().to_string())
        .bind(rating)
        .execute(&pool)
        .await
        .unwrap();
    }
    let session = sessions::start(&pool, ana, clock.now()).await.unwrap();
    let get = |query: &str| {
        let query = query.to_string();
        let (app, session) = (app.clone(), session.clone());
        async move {
            app.oneshot(
                Request::get(format!("/api/leaderboard?variant=CLASSIC{query}"))
                    .header(header::COOKIE, format!("BEELOT_SESSION={session}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap()
        }
    };

    let all_time = body_json(get("").await).await;
    assert_eq!(
        all_time["rows"][0]["name"], "Ana",
        "the all-time ranking stays available"
    );
    assert_eq!(all_time["season"], Value::Null);
    assert_eq!(all_time["seasons"][0]["id"], now.to_string());
    assert_eq!(all_time["seasons"][0]["current"], true);
    assert_eq!(all_time["seasons"][1]["id"], "2020-Q1");

    let current = body_json(get("&season=current").await).await;
    assert_eq!(current["season"]["id"], now.to_string());
    assert_eq!(current["rows"][0]["name"], "Ben");
    assert_eq!(current["rows"][1]["rating"], 1400);
    assert_eq!(
        current["mine"]["rank"], 2,
        "the player's own place is the season's"
    );

    let by_name = body_json(get(&format!("&season={now}")).await).await;
    assert_eq!(by_name["rows"], current["rows"]);

    let old = body_json(get("&season=2020-Q1").await).await;
    assert_eq!(old["season"]["startsAt"], "2020-01-01T00:00:00Z");
    assert_eq!(old["season"]["endsAt"], "2020-04-01T00:00:00Z");
    assert_eq!(old["rows"].as_array().unwrap().len(), 1);
    assert_eq!(old["mine"]["rank"], 1);

    for bad in ["&season=nonsense", "&season=2999-Q1"] {
        assert_eq!(get(bad).await.status(), 400, "{bad}");
    }
}

#[tokio::test]
async fn the_season_queries_use_the_season_index() {
    let pool = db::test_pool().await;
    for index in 0..300 {
        let player = account(&pool, &format!("Player {index}")).await;
        sqlx::query(
            "INSERT INTO season_rating (season, account_id, variant, rating, deviation, volatility, matches, \
             updated_at) VALUES ('2026-Q4', ?, 'CLASSIC', ?, 100, 0.06, 12, NOW(6))",
        )
        .bind(player.hyphenated().to_string())
        .bind(1000.0 + f64::from(index))
        .execute(&pool)
        .await
        .unwrap();
    }
    sqlx::query(sqlx::AssertSqlSafe(
        "ANALYZE TABLE season_rating".to_string(),
    ))
    .fetch_all(&pool)
    .await
    .unwrap();
    use sqlx::Row;
    for statement in [ratings::SEASON_TOP_SQL, ratings::SEASON_LISTED_ABOVE_SQL] {
        let sql = format!("EXPLAIN {statement}");
        let mut query = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind("2026-Q4")
            .bind("CLASSIC")
            .bind(MIN_MATCHES);
        query = if statement.contains("LIMIT") {
            query.bind(50_i64)
        } else {
            query.bind(1500.0_f64)
        };
        let used: Vec<Option<String>> = query
            .fetch_all(&pool)
            .await
            .unwrap()
            .iter()
            .map(|row| row.get("key"))
            .collect();
        assert!(
            used.iter()
                .flatten()
                .any(|key| key == "season_rating_board_idx"),
            "{statement} does not use the index: {used:?}"
        );
    }
}

#[tokio::test]
async fn coiffeur_has_a_ranking_of_its_own() {
    let pool = db::test_pool().await;
    let (state, _) = state_with(Config::default());
    let response = router(state.with_pool(pool))
        .oneshot(
            Request::get("/api/leaderboard?variant=COIFFEUR")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
}
