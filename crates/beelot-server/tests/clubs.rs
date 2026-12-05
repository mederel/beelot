//! Clubs (US-232): creating a club, joining with its code, members-only visibility, the owner's rules, and the
//! leaderboard of the matches members played against each other.

mod common;
#[path = "common/db.rs"]
mod db;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use beelot_server::app::router;
use beelot_server::auth::sessions;
use beelot_server::clock::{Clock, FakeClock};
use beelot_server::config::Config;
use beelot_server::db::accounts::{self, Account};
use common::{call, state_with};
use serde_json::{Value, json};
use sqlx::MySqlPool;
use uuid::Uuid;

/// An account with a session, signed in.
async fn player(pool: &MySqlPool, clock: &Arc<FakeClock>, name: &str) -> (Uuid, String) {
    let account = Account::new(Uuid::new_v4(), name.into(), clock.now());
    accounts::insert(pool, &account).await.unwrap();
    let session = sessions::start(pool, account.id, clock.now())
        .await
        .unwrap();
    (account.id, session)
}

const CSRF: &str = "5f0c9a2e-test-csrf-token";

fn authed(method: &str, uri: &str, session: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(
            header::COOKIE,
            format!("BEELOT_SESSION={session}; XSRF-TOKEN={CSRF}"),
        )
        .header("X-XSRF-TOKEN", CSRF)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn get(uri: &str, session: Option<&str>) -> Request<Body> {
    let mut builder = Request::get(uri);
    if let Some(session) = session {
        builder = builder.header(header::COOKIE, format!("BEELOT_SESSION={session}"));
    }
    builder.body(Body::empty()).unwrap()
}

async fn post(app: &axum::Router, uri: &str, session: &str, body: Value) -> (StatusCode, Value) {
    call(app, authed("POST", uri, session, body)).await
}

/// A recorded match: four seats, each `(account, team)`, and the team that won.
async fn record_match(pool: &MySqlPool, seats: &[(Uuid, &str, &str)], winning_team: &str) -> Uuid {
    let match_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO match_record (id, ended_at, mode, variant, north_south_score, east_west_score, winning_team) \
         VALUES (?, NOW(6), 'PUBLIC', 'CLASSIC', 1510, 320, ?)",
    )
    .bind(match_id.hyphenated().to_string())
    .bind(winning_team)
    .execute(pool)
    .await
    .unwrap();
    for (position, (account, team, name)) in seats.iter().enumerate() {
        sqlx::query(
            "INSERT INTO match_seat (match_id, position, account_id, name, team, bot) VALUES (?, ?, ?, ?, ?, FALSE)",
        )
        .bind(match_id.hyphenated().to_string())
        .bind(position as i32)
        .bind(account.hyphenated().to_string())
        .bind(name)
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
    }
    match_id
}

#[tokio::test]
async fn clubs_need_a_sign_in() {
    let pool = db::test_pool().await;
    let (state, _clock) = state_with(Config::default());
    let app = router(state.with_pool(pool));

    let (status, _) = call(&app, get("/api/clubs", None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, body) = call(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/clubs")
            .header("content-type", "application/json")
            .body(Body::from(json!({ "name": "Chess club" }).to_string()))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"], "sign-in-required");
}

#[tokio::test]
async fn create_join_and_show_a_club() {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let app = router(state.with_pool(pool.clone()));
    let (owner, owner_session) = player(&pool, &clock, "Owner").await;
    let (_friend, friend_session) = player(&pool, &clock, "Friend").await;
    let (_stranger, stranger_session) = player(&pool, &clock, "Stranger").await;

    // A name is required, and at most 30 characters.
    let (status, _) = post(&app, "/api/clubs", &owner_session, json!({ "name": "  " })).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let long = "x".repeat(31);
    let (status, _) = post(&app, "/api/clubs", &owner_session, json!({ "name": long })).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // The owner creates the club and finds it in their list.
    let (status, club) = post(
        &app,
        "/api/clubs",
        &owner_session,
        json!({ "name": "Chess club" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(club["name"], "Chess club");
    assert_eq!(club["owner"], owner.to_string());
    let code = club["code"].as_str().unwrap().to_owned();
    let id = club["id"].as_str().unwrap().to_owned();
    let (status, list) = call(&app, get("/api/clubs", Some(&owner_session))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["clubs"].as_array().unwrap().len(), 1);

    // A bad code is a conflict; the right code joins, twice with the same result.
    let (status, _) = post(
        &app,
        "/api/clubs/join",
        &friend_session,
        json!({ "code": "no-such-code" }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, joined) = post(
        &app,
        "/api/clubs/join",
        &friend_session,
        json!({ "code": code }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(joined["id"], id);
    let (status, _) = post(
        &app,
        "/api/clubs/join",
        &friend_session,
        json!({ "code": club["code"].clone() }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // A member sees the club and both members; a stranger sees nothing.
    let (status, details) = call(
        &app,
        get(&format!("/api/clubs/{id}"), Some(&friend_session)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let members = details["members"].as_array().unwrap();
    assert_eq!(members.len(), 2);
    assert!(members.iter().any(|m| m["name"] == "Owner"));
    assert!(members.iter().any(|m| m["name"] == "Friend"));
    let (status, _) = call(
        &app,
        get(&format!("/api/clubs/{id}"), Some(&stranger_session)),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(&app, get(&format!("/api/clubs/{id}"), None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = call(
        &app,
        get(
            &format!("/api/clubs/{id}/leaderboard"),
            Some(&stranger_session),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_leaderboard_counts_the_matches_between_members() {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let app = router(state.with_pool(pool.clone()));
    let (owner, owner_session) = player(&pool, &clock, "Owner").await;
    let (ana, ana_session) = player(&pool, &clock, "Ana").await;
    let (ben, _ben_session) = player(&pool, &clock, "Ben").await;
    let (outsider, _outsider_session) = player(&pool, &clock, "Outsider").await;
    let (other, _other_session) = player(&pool, &clock, "Other").await;
    let (third, _third_session) = player(&pool, &clock, "Third").await;

    let (status, club) = post(
        &app,
        "/api/clubs",
        &owner_session,
        json!({ "name": "Club" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id = club["id"].as_str().unwrap().to_owned();
    let code = club["code"].as_str().unwrap().to_owned();
    let (status, _) = post(
        &app,
        "/api/clubs/join",
        &ana_session,
        json!({ "code": code.clone() }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = post(
        &app,
        "/api/clubs/join",
        &_ben_session,
        json!({ "code": code }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Two matches between members: Owner and Ana win both, Ben loses both. A match with a single member does not count.
    record_match(
        &pool,
        &[
            (owner, "NORTH_SOUTH", "Owner"),
            (ana, "NORTH_SOUTH", "Ana"),
            (ben, "EAST_WEST", "Ben"),
            (outsider, "EAST_WEST", "Outsider"),
        ],
        "NORTH_SOUTH",
    )
    .await;
    record_match(
        &pool,
        &[
            (ben, "NORTH_SOUTH", "Ben"),
            (outsider, "NORTH_SOUTH", "Outsider"),
            (owner, "EAST_WEST", "Owner"),
            (ana, "EAST_WEST", "Ana"),
        ],
        "EAST_WEST",
    )
    .await;
    record_match(
        &pool,
        &[
            (owner, "NORTH_SOUTH", "Owner"),
            (outsider, "NORTH_SOUTH", "Outsider"),
            (other, "EAST_WEST", "Other"),
            (third, "EAST_WEST", "Third"),
        ],
        "NORTH_SOUTH",
    )
    .await;

    let (status, board) = call(
        &app,
        get(&format!("/api/clubs/{id}/leaderboard"), Some(&ana_session)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let rows = board["rows"].as_array().unwrap();
    assert_eq!(
        rows.len(),
        3,
        "the outsider's matches do not count: {rows:?}"
    );
    // Ties are ordered by name, so look the rows up instead of assuming a position.
    let row = |name: &str| rows.iter().find(|r| r["name"] == name).unwrap().clone();
    let owner = row("Owner");
    assert_eq!(owner["matches"], 2);
    assert_eq!(owner["wins"], 2);
    assert_eq!(owner["rank"], 1);
    let ana = row("Ana");
    assert_eq!(ana["matches"], 2);
    assert_eq!(ana["wins"], 2);
    assert_eq!(ana["rank"], 1, "equal wins and matches share a rank");
    let ben = row("Ben");
    assert_eq!(ben["matches"], 2);
    assert_eq!(ben["wins"], 0);
    assert_eq!(ben["rank"], 3);
}

#[tokio::test]
async fn only_the_owner_manages_the_club() {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let app = router(state.with_pool(pool.clone()));
    let (owner, owner_session) = player(&pool, &clock, "Owner").await;
    let (member, member_session) = player(&pool, &clock, "Member").await;

    let (status, club) = post(
        &app,
        "/api/clubs",
        &owner_session,
        json!({ "name": "Club" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id = club["id"].as_str().unwrap().to_owned();
    let code = club["code"].as_str().unwrap().to_owned();
    let (status, _) = post(
        &app,
        "/api/clubs/join",
        &member_session,
        json!({ "code": code }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // A member cannot delete the club, remove members, or be removed by anyone but the owner.
    let (status, _) = call(
        &app,
        authed(
            "DELETE",
            &format!("/api/clubs/{id}"),
            &member_session,
            Value::Null,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(
        &app,
        authed(
            "DELETE",
            &format!("/api/clubs/{id}/members/{owner}"),
            &member_session,
            Value::Null,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // The owner cannot leave; deleting the club is how they leave.
    let (status, _) = post(
        &app,
        &format!("/api/clubs/{id}/leave"),
        &owner_session,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // The owner removes the member; the member then sees no club.
    let (status, _) = call(
        &app,
        authed(
            "DELETE",
            &format!("/api/clubs/{id}/members/{member}"),
            &owner_session,
            Value::Null,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(
        &app,
        get(&format!("/api/clubs/{id}"), Some(&member_session)),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // A member leaves on their own.
    let (status, _) = post(
        &app,
        "/api/clubs/join",
        &member_session,
        json!({ "code": club["code"].clone() }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = post(
        &app,
        &format!("/api/clubs/{id}/leave"),
        &member_session,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // The owner deletes the club; it is gone for everyone.
    let (status, _) = call(
        &app,
        authed(
            "DELETE",
            &format!("/api/clubs/{id}"),
            &owner_session,
            Value::Null,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(&app, get(&format!("/api/clubs/{id}"), Some(&owner_session))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
