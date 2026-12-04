//! Seasonal leaderboards (US-230), on MariaDB: a match rates the all-time ratings and those of the season it ended in, a
//! season starts again from a new player's rating, and the boards of two seasons are apart.

mod common;
#[path = "common/db.rs"]
mod db;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use beelot_game::{Team, Variant};
use beelot_server::app::router;
use beelot_server::auth::sessions;
use beelot_server::clock::Clock;
use beelot_server::config::Config;
use beelot_server::db::accounts::{self, Account};
use beelot_server::db::ratings::{self, MIN_MATCHES};
use beelot_server::history::HistoryRecorder;
use beelot_server::rating::Glicko;
use beelot_server::tables::finished::{FinishedMatch, FinishedSeat, MatchSink, Mode};
use common::{body_json, state_with};
use serde_json::Value;
use sqlx::MySqlPool;
use time::OffsetDateTime;
use time::macros::datetime;
use tower::ServiceExt;
use uuid::Uuid;

async fn account(pool: &MySqlPool, name: &str) -> Uuid {
    let account = Account::new(Uuid::new_v4(), name.into(), datetime!(2026-10-24 12:00 UTC));
    accounts::insert(pool, &account).await.unwrap();
    account.id
}

/// A public match of four humans: North and South (seats 0 and 2) win, East and West lose.
fn public_match(players: [Uuid; 4], ended_at: OffsetDateTime) -> FinishedMatch {
    FinishedMatch {
        id: Uuid::new_v4(),
        ended_at,
        mode: Mode::Public,
        variant: Variant::Classic,
        difficulty: None,
        north_south_score: 1010,
        east_west_score: 600,
        winning_team: Some(Team::NorthSouth),
        standings: Vec::new(),
        seats: players
            .iter()
            .enumerate()
            .map(|(seat, account)| FinishedSeat {
                account: Some(*account),
                name: format!("P{seat}"),
                bot: false,
            })
            .collect(),
        rounds: Vec::new(),
        announcements: false,
        all_trumps: false,
        target: 1_000,
        undos: 0,
    }
}

async fn four(pool: &MySqlPool) -> [Uuid; 4] {
    [
        account(pool, "Ana").await,
        account(pool, "Ben").await,
        account(pool, "Cleo").await,
        account(pool, "Dan").await,
    ]
}

async fn season_of(pool: &MySqlPool, account: Uuid, season: &str) -> Option<ratings::StoredRating> {
    ratings::of_variant_in_season(pool, account, season, "CLASSIC")
        .await
        .unwrap()
}

#[tokio::test]
async fn a_match_rates_the_all_time_and_the_seasonal_ratings() {
    let pool = db::test_pool().await;
    let players = four(&pool).await;
    HistoryRecorder::new(pool.clone())
        .record(public_match(players, datetime!(2026-11-02 20:00 UTC)))
        .await;
    for (index, account) in players.iter().enumerate() {
        let all_time = ratings::of_variant(&pool, *account, "CLASSIC")
            .await
            .unwrap()
            .unwrap();
        let seasonal = season_of(&pool, *account, "2026-Q4").await.unwrap();
        assert_eq!(seasonal.matches, 1);
        // Both start from a new player's rating, so the first match moves them the same way.
        assert_eq!(seasonal.glicko, all_time.glicko);
        assert_eq!(
            seasonal.glicko.rating > Glicko::NEW.rating,
            index % 2 == 0,
            "winners go up, losers down"
        );
    }
    assert!(season_of(&pool, players[0], "2026-Q3").await.is_none());
    assert!(season_of(&pool, players[0], "2027-Q1").await.is_none());
}

#[tokio::test]
async fn a_match_belongs_to_the_season_it_ended_in_and_the_next_season_starts_again() {
    let pool = db::test_pool().await;
    let players = four(&pool).await;
    let recorder = HistoryRecorder::new(pool.clone());
    // The last instants of 2026-Q4, then the first of 2027-Q1: the second match straddles the boundary (it was played
    // in the old season but ended in the new one) and counts in the new one, as a whole.
    recorder
        .record(public_match(
            players,
            datetime!(2026-12-31 23:59:59.999999 UTC),
        ))
        .await;
    recorder
        .record(public_match(players, datetime!(2027-01-01 0:00 UTC)))
        .await;

    let old = season_of(&pool, players[0], "2026-Q4").await.unwrap();
    let new = season_of(&pool, players[0], "2027-Q1").await.unwrap();
    assert_eq!((old.matches, new.matches), (1, 1));
    // The new season starts again: after one match it is where a first match puts a new player, not after two.
    assert_eq!(new.glicko, old.glicko);
    let all_time = ratings::of_variant(&pool, players[0], "CLASSIC")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(all_time.matches, 2, "the all-time rating goes on");
    assert!(all_time.glicko.rating > new.glicko.rating);
    // Every player of the straddling match has it in the same season.
    for account in players {
        assert_eq!(
            season_of(&pool, account, "2026-Q4").await.unwrap().matches,
            1
        );
        assert_eq!(
            season_of(&pool, account, "2027-Q1").await.unwrap().matches,
            1
        );
    }
}

async fn seasonal(pool: &MySqlPool, name: &str, season: &str, rating: f64, matches: i32) -> Uuid {
    let id = account(pool, name).await;
    sqlx::query(
        "INSERT INTO season_rating (account_id, season, variant, rating, deviation, volatility, matches, updated_at) \
         VALUES (?, ?, 'CLASSIC', ?, 100, 0.06, ?, NOW(6))",
    )
    .bind(id.hyphenated().to_string())
    .bind(season)
    .bind(rating)
    .bind(matches)
    .execute(pool)
    .await
    .unwrap();
    id
}

async fn get(app: &axum::Router, uri: &str, session: Option<&str>) -> (StatusCode, Value) {
    let mut request = Request::get(uri);
    if let Some(session) = session {
        request = request.header(header::COOKIE, format!("BEELOT_SESSION={session}"));
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = if status == StatusCode::OK {
        body_json(response).await
    } else {
        Value::Null
    };
    (status, body)
}

#[tokio::test]
async fn the_boards_of_two_seasons_are_apart_and_the_players_rank_is_in_the_season() {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let app = router(state.with_pool(pool.clone()));
    // The clock is in 2026-Q4.
    seasonal(&pool, "Ana", "2026-Q3", 1800.0, MIN_MATCHES).await;
    let me = seasonal(&pool, "Me", "2026-Q3", 1500.0, MIN_MATCHES).await;
    seasonal(&pool, "Ben", "2026-Q4", 1600.0, MIN_MATCHES).await;
    seasonal(&pool, "Few", "2026-Q4", 1900.0, MIN_MATCHES - 1).await;
    sqlx::query(
        "INSERT INTO season_rating (account_id, season, variant, rating, deviation, volatility, matches, updated_at) \
         VALUES (?, '2026-Q4', 'CLASSIC', 1400, 100, 0.06, ?, NOW(6))",
    )
    .bind(me.hyphenated().to_string())
    .bind(MIN_MATCHES)
    .execute(&pool)
    .await
    .unwrap();
    let session = sessions::start(&pool, me, clock.now()).await.unwrap();

    let (_, current) = get(
        &app,
        "/api/leaderboard?variant=CLASSIC&season=current",
        Some(&session),
    )
    .await;
    assert_eq!(current["season"], "2026-Q4");
    let names: Vec<_> = current["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["Ben", "Me"],
        "only the season's listed players, best first"
    );
    assert_eq!(current["mine"]["rank"], 2);
    assert_eq!(current["mine"]["rating"], 1400);

    let (_, past) = get(
        &app,
        "/api/leaderboard?variant=CLASSIC&season=2026-Q3",
        Some(&session),
    )
    .await;
    let names: Vec<_> = past["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Ana", "Me"]);
    assert_eq!(past["mine"]["rank"], 2);

    let (_, all) = get(&app, "/api/leaderboard?variant=CLASSIC", None).await;
    assert_eq!(all["season"], "all");
    assert_eq!(
        all["rows"].as_array().unwrap().len(),
        0,
        "the all-time board holds no seasonal rating"
    );

    let (_, seasons) = get(&app, "/api/leaderboard/seasons", None).await;
    assert_eq!(seasons["current"], "2026-Q4");
    assert_eq!(
        seasons["seasons"],
        serde_json::json!(["2026-Q4", "2026-Q3"])
    );
}

#[tokio::test]
async fn an_unknown_season_is_refused_and_the_current_one_is_listed_before_anybody_is_rated() {
    let pool = db::test_pool().await;
    let (state, _) = state_with(Config::default());
    let app = router(state.with_pool(pool));
    for season in ["2026-Q5", "x", "2026-q4", ""] {
        let (status, _) = get(
            &app,
            &format!("/api/leaderboard?variant=CLASSIC&season={season}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{season:?}");
    }
    let (_, seasons) = get(&app, "/api/leaderboard/seasons", None).await;
    assert_eq!(seasons["seasons"], serde_json::json!(["2026-Q4"]));
}
