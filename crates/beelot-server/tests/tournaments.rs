//! Tournaments (US-232, part 2): scheduling, registering a pair, the bracket with its byes, the result a finished private
//! table brings back through the history, the owner's word for a no-show, and the start of the tournaments that are due.

mod common;
#[path = "common/db.rs"]
mod db;

use std::sync::Arc;
use time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use beelot_game::{Team, Variant};
use beelot_server::app::router;
use beelot_server::auth::sessions;
use beelot_server::clock::{Clock, FakeClock};
use beelot_server::config::Config;
use beelot_server::db::accounts::{self, Account};
use beelot_server::db::tournaments;
use beelot_server::history::HistoryRecorder;
use beelot_server::tables::finished::{FinishedMatch, FinishedSeat, MatchSink, Mode};
use common::{call, state_with};
use serde_json::{Value, json};
use sqlx::MySqlPool;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use uuid::Uuid;

const CSRF: &str = "5f0c9a2e-test-csrf-token";

struct Player {
    id: Uuid,
    session: String,
}

async fn player(pool: &MySqlPool, clock: &Arc<FakeClock>, name: &str) -> Player {
    let account = Account::new(Uuid::new_v4(), name.into(), clock.now());
    accounts::insert(pool, &account).await.unwrap();
    let session = sessions::start(pool, account.id, clock.now())
        .await
        .unwrap();
    Player {
        id: account.id,
        session,
    }
}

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

async fn post(app: &axum::Router, uri: &str, who: &Player, body: Value) -> (StatusCode, Value) {
    call(app, authed("POST", uri, &who.session, body)).await
}

async fn delete(app: &axum::Router, uri: &str, who: &Player) -> (StatusCode, Value) {
    call(app, authed("DELETE", uri, &who.session, json!({}))).await
}

async fn show(app: &axum::Router, id: &str, who: &Player) -> Value {
    let (status, body) = call(
        app,
        get(&format!("/api/tournaments/{id}"), Some(&who.session)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

fn in_one_hour(clock: &FakeClock) -> String {
    (clock.now() + Duration::seconds(3600))
        .format(&Rfc3339)
        .unwrap()
}

/// A club with its owner and `members` more players; the first of the tuple is the owner.
struct Setup {
    app: axum::Router,
    pool: MySqlPool,
    clock: Arc<FakeClock>,
    club: String,
    owner: Player,
    members: Vec<Player>,
}

async fn setup(members: usize) -> Setup {
    let pool = db::test_pool().await;
    let (state, clock) = state_with(Config::default());
    let app = router(state.with_pool(pool.clone()));
    let owner = player(&pool, &clock, "Owner").await;
    let (status, club) = post(&app, "/api/clubs", &owner, json!({ "name": "Club" })).await;
    assert_eq!(status, StatusCode::OK);
    let code = club["code"].as_str().unwrap().to_owned();
    let mut joined = Vec::new();
    for number in 0..members {
        let member = player(&pool, &clock, &format!("Member {number}")).await;
        let (status, _) = post(&app, "/api/clubs/join", &member, json!({ "code": code })).await;
        assert_eq!(status, StatusCode::OK);
        joined.push(member);
    }
    Setup {
        app,
        pool,
        clock,
        club: club["id"].as_str().unwrap().to_owned(),
        owner,
        members: joined,
    }
}

impl Setup {
    async fn schedule(&self) -> String {
        let (status, body) = post(
            &self.app,
            &format!("/api/clubs/{}/tournaments", self.club),
            &self.owner,
            json!({ "name": "Spring cup", "startsAt": in_one_hour(&self.clock) }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["status"], "open");
        body["id"].as_str().unwrap().to_owned()
    }

    async fn register(&self, tournament: &str, captain: &Player, partner: &Player) {
        let (status, body) = post(
            &self.app,
            &format!("/api/tournaments/{tournament}/register"),
            captain,
            json!({ "partner": partner.id }),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
        // The pairs are seeded in the order they register: a second apart keeps that order.
        self.clock.advance(Duration::seconds(1));
    }
}

/// A finished private table: the first pair sits North and South, the second East and West.
async fn play(
    pool: &MySqlPool,
    mode: Mode,
    north_south: [&Player; 2],
    east_west: [&Player; 2],
    north_south_won: bool,
) {
    let seat = |who: &Player, name: &str| FinishedSeat {
        account: Some(who.id),
        name: name.into(),
        bot: false,
    };
    HistoryRecorder::new(pool.clone())
        .record(FinishedMatch {
            id: Uuid::new_v4(),
            ended_at: OffsetDateTime::now_utc(),
            mode,
            variant: Variant::Classic,
            difficulty: None,
            north_south_score: if north_south_won { 1510 } else { 320 },
            east_west_score: if north_south_won { 320 } else { 1510 },
            winning_team: Some(if north_south_won {
                Team::NorthSouth
            } else {
                Team::EastWest
            }),
            standings: Vec::new(),
            seats: vec![
                seat(north_south[0], "N"),
                seat(east_west[0], "E"),
                seat(north_south[1], "S"),
                seat(east_west[1], "W"),
            ],
            rounds: Vec::new(),
            hands: Vec::new(),
            announcements: false,
            all_trumps: false,
            target: 1_000,
            undos: 0,
        })
        .await;
}

fn bracket_match(details: &Value, round: u64, slot: u64) -> Value {
    details["matches"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["round"] == round && m["slot"] == slot)
        .unwrap_or_else(|| panic!("no match {round}/{slot} in {details}"))
        .clone()
}

#[tokio::test]
async fn tournaments_need_a_sign_in() {
    let s = setup(0).await;
    let (status, _) = call(&s.app, get("/api/tournaments/not-an-id", None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = call(
        &s.app,
        get(&format!("/api/clubs/{}/tournaments", s.club), None),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn only_the_owner_schedules_and_only_members_see() {
    let s = setup(1).await;
    let stranger = player(&s.pool, &s.clock, "Stranger").await;
    let uri = format!("/api/clubs/{}/tournaments", s.club);
    let body = |starts_at: String| json!({ "name": "Cup", "startsAt": starts_at });

    // A member who is not the owner is refused; so is a start in the past; a stranger sees no club.
    let (status, error) = post(&s.app, &uri, &s.members[0], body(in_one_hour(&s.clock))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(error["reason"], "not-the-owner");
    let past = (s.clock.now() - Duration::seconds(60))
        .format(&Rfc3339)
        .unwrap();
    let (status, error) = post(&s.app, &uri, &s.owner, body(past)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(error["error"], "start-in-the-past");
    let (status, _) = post(&s.app, &uri, &s.owner, body("tomorrow".into())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = post(&s.app, &uri, &stranger, body(in_one_hour(&s.clock))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let tournament = s.schedule().await;
    let (status, list) = call(&s.app, get(&uri, Some(&s.members[0].session))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["tournaments"][0]["id"], tournament);
    let (status, _) = call(&s.app, get(&uri, Some(&stranger.session))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(
        &s.app,
        get(
            &format!("/api/tournaments/{tournament}"),
            Some(&stranger.session),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let details = show(&s.app, &tournament, &s.members[0]).await;
    assert_eq!(details["name"], "Spring cup");
    assert_eq!(details["pairs"], json!([]));
}

#[tokio::test]
async fn a_pair_registers_once_and_may_withdraw_until_the_start() {
    let s = setup(4).await;
    let outsider = player(&s.pool, &s.clock, "Outsider").await;
    let tournament = s.schedule().await;
    let uri = format!("/api/tournaments/{tournament}/register");
    let (a, b, c, d) = (&s.members[0], &s.members[1], &s.members[2], &s.members[3]);

    let (status, error) = post(&s.app, &uri, a, json!({ "partner": a.id })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    let (status, error) = post(&s.app, &uri, a, json!({ "partner": outsider.id })).await;
    assert_eq!(
        (status, &error["error"]),
        (StatusCode::CONFLICT, &json!("partner-not-a-member"))
    );
    s.register(&tournament, a, b).await;
    // Neither the captain nor the partner can be in a second pair.
    for (who, partner) in [(a, c), (b, c), (c, a), (c, b)] {
        let (status, error) = post(&s.app, &uri, who, json!({ "partner": partner.id })).await;
        assert_eq!(
            (status, &error["error"]),
            (StatusCode::CONFLICT, &json!("already-registered"))
        );
    }
    // The partner withdraws the pair, and both are free again.
    let (status, _) = delete(&s.app, &uri, b).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = delete(&s.app, &uri, b).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    s.register(&tournament, c, a).await;
    s.register(&tournament, b, d).await;
    assert_eq!(
        show(&s.app, &tournament, a).await["pairs"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // Once the start time has passed, nobody registers.
    s.clock.advance(Duration::seconds(2 * 3600));
    let (status, error) = post(
        &s.app,
        &uri,
        &s.owner,
        json!({ "partner": s.members[0].id }),
    )
    .await;
    assert_eq!(
        (status, &error["error"]),
        (StatusCode::CONFLICT, &json!("registration-closed"))
    );
}

#[tokio::test]
async fn three_pairs_play_a_bracket_with_a_bye_through_to_the_champions() {
    let s = setup(5).await;
    let tournament = s.schedule().await;
    let m = &s.members;
    s.register(&tournament, &s.owner, &m[0]).await; // seed 0
    s.register(&tournament, &m[1], &m[2]).await; // seed 1
    s.register(&tournament, &m[3], &m[4]).await; // seed 2

    // Only the owner starts, and only once.
    let start = format!("/api/tournaments/{tournament}/start");
    let (status, _) = post(&s.app, &start, &m[0], json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = post(&s.app, &start, &s.owner, json!({})).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, error) = post(&s.app, &start, &s.owner, json!({})).await;
    assert_eq!(
        (status, &error["error"]),
        (StatusCode::CONFLICT, &json!("registration-closed"))
    );

    // The first seed has a bye and waits in the final; the other two pairs meet first.
    let details = show(&s.app, &tournament, &m[0]).await;
    assert_eq!(details["status"], "running");
    let bye = bracket_match(&details, 0, 0);
    assert_eq!(
        (&bye["a"], &bye["b"], &bye["winner"]),
        (&json!(0), &json!(null), &json!(0))
    );
    let semi = bracket_match(&details, 0, 1);
    assert_eq!(
        (&semi["a"], &semi["b"], &semi["winner"]),
        (&json!(1), &json!(2), &json!(null))
    );
    let final_ = bracket_match(&details, 1, 0);
    assert_eq!((&final_["a"], &final_["b"]), (&json!(0), &json!(null)));

    // Tables that decide nothing: a public table, and a private one between pairs who do not play each other.
    play(&s.pool, Mode::Public, [&m[1], &m[2]], [&m[3], &m[4]], true).await;
    play(
        &s.pool,
        Mode::Private,
        [&s.owner, &m[0]],
        [&m[1], &m[2]],
        true,
    )
    .await;
    let details = show(&s.app, &tournament, &m[0]).await;
    assert_eq!(bracket_match(&details, 0, 1)["winner"], json!(null));
    assert_eq!(bracket_match(&details, 1, 0)["b"], json!(null));

    // The semifinal's private table: seed 2 sits North and South, seed 1 East and West, partners in either seat.
    play(&s.pool, Mode::Private, [&m[4], &m[3]], [&m[1], &m[2]], true).await;
    let details = show(&s.app, &tournament, &m[0]).await;
    let semi = bracket_match(&details, 0, 1);
    assert_eq!(semi["winner"], 2);
    assert!(semi["matchId"].is_string());
    assert_eq!(bracket_match(&details, 1, 0)["b"], 2);

    // The final, won by the first seed, makes its pair the champions.
    play(
        &s.pool,
        Mode::Private,
        [&m[3], &m[4]],
        [&s.owner, &m[0]],
        false,
    )
    .await;
    let details = show(&s.app, &tournament, &m[0]).await;
    assert_eq!(details["status"], "finished");
    assert_eq!(details["champions"]["captain"], s.owner.id.to_string());
    assert_eq!(details["champions"]["partnerName"], "Member 0");
    assert_eq!(bracket_match(&details, 1, 0)["winner"], 0);

    // A finished tournament takes no more results.
    let (status, error) = post(
        &s.app,
        &format!("/api/tournaments/{tournament}/matches/1/0/result"),
        &s.owner,
        json!({ "winner": m[3].id }),
    )
    .await;
    assert_eq!(
        (status, &error["error"]),
        (StatusCode::CONFLICT, &json!("match-not-ready"))
    );
}

#[tokio::test]
async fn the_owner_gives_the_result_of_a_pair_that_did_not_turn_up() {
    let s = setup(3).await;
    let tournament = s.schedule().await;
    let m = &s.members;
    let result = format!("/api/tournaments/{tournament}/matches/0/0/result");
    s.register(&tournament, &m[0], &m[1]).await;
    // One pair is not enough to start.
    let start = format!("/api/tournaments/{tournament}/start");
    let (status, error) = post(&s.app, &start, &s.owner, json!({})).await;
    assert_eq!(
        (status, &error["error"]),
        (StatusCode::CONFLICT, &json!("not-enough-pairs"))
    );
    s.register(&tournament, &m[2], &s.owner).await;
    // The bracket does not exist before the start.
    let (status, _) = post(&s.app, &result, &s.owner, json!({ "winner": m[0].id })).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = post(&s.app, &start, &s.owner, json!({})).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Only the owner, and only the captain of one of the two pairs.
    let (status, _) = post(&s.app, &result, &m[0], json!({ "winner": m[0].id })).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = post(&s.app, &result, &s.owner, json!({ "winner": m[1].id })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = post(
        &s.app,
        &format!("/api/tournaments/{tournament}/matches/5/0/result"),
        &s.owner,
        json!({ "winner": m[0].id }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = post(&s.app, &result, &s.owner, json!({ "winner": m[2].id })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let details = show(&s.app, &tournament, &m[1]).await;
    assert_eq!(details["status"], "finished");
    assert_eq!(details["champions"]["captain"], m[2].id.to_string());
    assert_eq!(bracket_match(&details, 0, 0)["matchId"], json!(null));
}

#[tokio::test]
async fn the_tournaments_that_are_due_start_or_are_cancelled() {
    let s = setup(3).await;
    let ready = s.schedule().await;
    let empty = s.schedule().await;
    let later = s.schedule().await;
    s.register(&ready, &s.members[0], &s.members[1]).await;
    s.register(&ready, &s.members[2], &s.owner).await;
    s.register(&empty, &s.members[0], &s.members[1]).await;
    sqlx::query("UPDATE tournament SET starts_at = starts_at + INTERVAL 1 DAY WHERE id = ?")
        .bind(later.as_str())
        .execute(&s.pool)
        .await
        .unwrap();

    // Nothing is due yet; two hours on, one starts and one, with a single pair, is cancelled.
    assert_eq!(
        tournaments::start_due(&s.pool, s.clock.now())
            .await
            .unwrap(),
        0
    );
    s.clock.advance(Duration::seconds(2 * 3600));
    assert_eq!(
        tournaments::start_due(&s.pool, s.clock.now())
            .await
            .unwrap(),
        1
    );
    assert_eq!(show(&s.app, &ready, &s.owner).await["status"], "running");
    assert_eq!(show(&s.app, &empty, &s.owner).await["status"], "cancelled");
    assert_eq!(show(&s.app, &later, &s.owner).await["status"], "open");
    assert_eq!(
        tournaments::start_due(&s.pool, s.clock.now())
            .await
            .unwrap(),
        0
    );
}
