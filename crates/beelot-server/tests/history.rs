//! The match history and the statistics, on MariaDB. Ports `MatchHistoryServiceTest` and
//! `MatchHistoryIntegrationTest`.

mod common;
#[path = "common/db.rs"]
mod db;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use beelot_game::board::SeatCard;
use beelot_game::bot::hints::CardReason;
use beelot_game::bot::replay::ReplayedTrick;
use beelot_game::differenzler::{DifferenzlerRound, Standing};
use beelot_game::scoring::{RoundResult, RoundSummary};
use beelot_game::{Card, Direction, Rank, Suit, rules};
use beelot_game::{Difficulty, Team, Trump, Variant};
use beelot_server::app::router;
use beelot_server::auth::sessions;
use beelot_server::clock::Clock;
use beelot_server::db::accounts::{self, Account};
use beelot_server::db::matches;
use beelot_server::db::mistakes::{self, NewCard, NewRound};
use beelot_server::history::HistoryRecorder;
use beelot_server::tables::finished::{FinishedMatch, FinishedSeat, MatchSink, Mode, RoundHand};
use common::{body_json, test_state_with_clock};
use serde_json::{Value, json};
use sqlx::MySqlPool;
use time::macros::datetime;
use tower::ServiceExt;
use uuid::Uuid;

const CSRF: &str = "5f0c9a2e-test-csrf-token";

async fn account(pool: &MySqlPool, name: &str) -> Uuid {
    let account = Account::new(Uuid::new_v4(), name.into(), datetime!(2026-10-24 12:00 UTC));
    accounts::insert(pool, &account).await.unwrap();
    account.id
}

fn result(made: bool, capot: Option<Team>, north_south: i32, east_west: i32) -> RoundResult {
    RoundResult {
        north_south_card_points: 100,
        east_west_card_points: 62,
        north_south_dix_de_der: 10,
        east_west_dix_de_der: 0,
        north_south_belote_bonus: 20,
        east_west_belote_bonus: 0,
        contract_made: made,
        north_south_awarded: north_south,
        east_west_awarded: east_west,
        north_south_bid: 0,
        east_west_bid: 0,
        capot_team: capot,
        north_south_announcements: 0,
        east_west_announcements: 0,
        announcements: Vec::new(),
    }
}

fn round(
    declaring: Team,
    contract: i32,
    coinched: bool,
    made: bool,
    capot: Option<Team>,
    ns: i32,
    ew: i32,
) -> RoundSummary {
    RoundSummary {
        recontra: false,
        doublings: 0,
        ends_match: false,
        multiplier: None,
        pushed: false,
        coiffeur: None,
        differenzler: None,
        declaring_team: declaring,
        trump: Trump::Hearts,
        contract_value: Some(contract),
        coinched,
        result: result(made, capot, ns, ew),
    }
}

fn finished(
    account: Option<Uuid>,
    rounds: Vec<RoundSummary>,
    announcements: bool,
) -> FinishedMatch {
    let seat = |account, name: &str, bot| FinishedSeat {
        account,
        name: name.into(),
        bot,
    };
    FinishedMatch {
        id: Uuid::new_v4(),
        ended_at: datetime!(2026-10-24 13:00:00.5 UTC),
        mode: Mode::Solo,
        variant: Variant::Contree,
        difficulty: Some(Difficulty::Challenging),
        north_south_score: 1010,
        east_west_score: 600,
        winning_team: Some(Team::NorthSouth),
        standings: Vec::new(),
        seats: vec![
            seat(account, "You", false),
            seat(None, "Camille", true),
            seat(None, "Luc", true),
            seat(None, "Manon", true),
        ],
        rounds,
        hands: Vec::new(),
        announcements,
        all_trumps: false,
        target: 1_000,
        undos: 0,
    }
}

async fn stored(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM match_record")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn stores_the_match_with_its_seats_and_rounds_and_names_seats_after_their_account() {
    let pool = db::test_pool().await;
    let chloe = account(&pool, "Lucky Otter 42").await;
    let match_ = finished(
        Some(chloe),
        vec![
            round(Team::NorthSouth, 100, false, true, None, 20, 0),
            round(
                Team::EastWest,
                160,
                true,
                false,
                Some(Team::NorthSouth),
                520,
                0,
            ),
        ],
        false,
    );
    HistoryRecorder::new(pool.clone())
        .record(match_.clone())
        .await;

    let found = matches::played_by(&pool, chloe).await.unwrap();
    assert_eq!(found.len(), 1);
    let stored = &found[0];
    assert_eq!(stored.id, match_.id);
    assert_eq!(stored.ended_at, match_.ended_at);
    assert_eq!(stored.mode, Mode::Solo);
    assert_eq!(stored.variant, Variant::Contree);
    assert_eq!(stored.difficulty, Some(Difficulty::Challenging));
    assert_eq!(stored.winning_team, Some(Team::NorthSouth));
    let names: Vec<&str> = stored.seats.iter().map(|seat| seat.name.as_str()).collect();
    assert_eq!(names, ["Lucky Otter 42", "Camille", "Luc", "Manon"]);
    let teams: Vec<Team> = stored.seats.iter().filter_map(|seat| seat.team).collect();
    assert_eq!(
        teams,
        [
            Team::NorthSouth,
            Team::EastWest,
            Team::NorthSouth,
            Team::EastWest
        ]
    );
    assert_eq!(stored.seats[0].account, Some(chloe));
    assert!(stored.seats[1].bot);
    let first = &stored.rounds[0];
    assert_eq!(first.declaring_team, Some(Team::NorthSouth));
    assert_eq!(first.trump, Trump::Hearts);
    assert_eq!(first.contract_value, Some(100));
    assert!(first.contract_made);
    assert_eq!(first.belote_team, Some(Team::NorthSouth));
    assert_eq!(first.capot_team, None);
    let second = &stored.rounds[1];
    assert!(second.coinched);
    assert!(!second.contract_made);
    assert_eq!(second.capot_team, Some(Team::NorthSouth));
    assert_eq!(second.north_south_points, 520);
}

/// A three-player match with no team: Bo, then the account holder, then Cy finish first, second and third.
fn individual(account: Uuid) -> FinishedMatch {
    let mut match_ = finished(Some(account), Vec::new(), false);
    match_.mode = Mode::Public;
    match_.variant = Variant::Differenzler;
    match_.north_south_score = 0;
    match_.east_west_score = 0;
    match_.winning_team = None;
    match_.target = 0;
    match_.seats.truncate(3);
    match_.seats[1].name = "Bo".into();
    match_.seats[1].bot = false;
    match_.standings = [(1, 4, 1), (0, 9, 2), (2, 30, 3)]
        .map(|(seat, total, place)| Standing { seat, total, place })
        .to_vec();
    let mut summary = round(Team::NorthSouth, 0, false, false, None, 0, 0);
    summary.contract_value = None;
    summary.differenzler = Some(DifferenzlerRound {
        dealer: 2,
        predictions: vec![50, 40, 60],
        points: vec![41, 44, 72],
    });
    match_.rounds = vec![summary];
    match_
}

#[tokio::test]
async fn stores_an_individual_match_with_places_predictions_and_no_team() {
    let pool = db::test_pool().await;
    let ana = account(&pool, "Ana").await;
    HistoryRecorder::new(pool.clone())
        .record(finished(
            Some(ana),
            vec![round(Team::NorthSouth, 100, false, true, None, 20, 0)],
            false,
        ))
        .await;
    HistoryRecorder::new(pool.clone())
        .record(individual(ana))
        .await;

    let found = matches::played_by(&pool, ana).await.unwrap();
    assert_eq!(found.len(), 2);
    let team = found.iter().find(|m| m.winning_team.is_some()).unwrap();
    assert_eq!(team.seats[0].place, None);
    assert_eq!(team.rounds[0].declaring_team, Some(Team::NorthSouth));
    assert!(team.rounds[0].seats.is_empty());
    let own = found.iter().find(|m| m.winning_team.is_none()).unwrap();
    assert_eq!(own.variant, Variant::Differenzler);
    let seats: Vec<_> = own
        .seats
        .iter()
        .map(|seat| (seat.team, seat.score, seat.place))
        .collect();
    assert_eq!(
        seats,
        [
            (None, Some(9), Some(2)),
            (None, Some(4), Some(1)),
            (None, Some(30), Some(3)),
        ]
    );
    assert_eq!(own.rounds[0].declaring_team, None);
    let predictions: Vec<_> = own.rounds[0]
        .seats
        .iter()
        .map(|seat| (seat.prediction, seat.points))
        .collect();
    assert_eq!(predictions, [(50, 41), (40, 44), (60, 72)]);
}

#[tokio::test]
async fn an_individual_match_moves_no_rating() {
    let pool = db::test_pool().await;
    let ana = account(&pool, "Ana").await;
    let mut match_ = individual(ana);
    for seat in &mut match_.seats {
        seat.bot = false;
    }
    // A full, all-human public table, which any other variant would rate.
    match_.seats.push(FinishedSeat {
        account: None,
        name: "Dee".into(),
        bot: false,
    });
    match_.rounds.clear();
    HistoryRecorder::new(pool.clone()).record(match_).await;
    assert_eq!(stored(&pool).await, 1);
    let ratings: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM rating")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(ratings, 0);
}

#[tokio::test]
async fn records_announcements() {
    let pool = db::test_pool().await;
    let eve = account(&pool, "Eve").await;
    let mut summary = round(Team::NorthSouth, 100, false, true, None, 160, 52);
    summary.contract_value = None;
    summary.result.north_south_announcements = 50;
    HistoryRecorder::new(pool.clone())
        .record(finished(Some(eve), vec![summary], true))
        .await;
    let stored = &matches::played_by(&pool, eve).await.unwrap()[0];
    assert!(stored.announcements);
    assert_eq!(stored.rounds[0].north_south_announcements, 50);
    assert_eq!(stored.rounds[0].east_west_announcements, 0);
    assert_eq!(stored.rounds[0].contract_value, None);
}

#[tokio::test]
async fn records_the_match_target() {
    let pool = db::test_pool().await;
    let fay = account(&pool, "Fay").await;
    let mut match_ = finished(
        Some(fay),
        vec![round(Team::NorthSouth, 80, false, true, None, 0, 0)],
        false,
    );
    match_.target = 1_500;
    HistoryRecorder::new(pool.clone()).record(match_).await;
    assert_eq!(
        matches::played_by(&pool, fay).await.unwrap()[0].target,
        1_500
    );
}

#[tokio::test]
async fn records_whether_the_match_played_all_trumps() {
    let pool = db::test_pool().await;
    let hal = account(&pool, "Hal").await;
    let mut summary = round(Team::NorthSouth, 100, false, true, None, 160, 2);
    summary.trump = Trump::NoTrumps;
    let mut match_ = finished(Some(hal), vec![summary], false);
    match_.all_trumps = true;
    HistoryRecorder::new(pool.clone()).record(match_).await;
    let stored = &matches::played_by(&pool, hal).await.unwrap()[0];
    assert!(stored.all_trumps);
    assert_eq!(stored.rounds[0].trump, Trump::NoTrumps);
}

#[tokio::test]
async fn matches_recorded_before_the_target_read_as_played_to_one_thousand() {
    let pool = db::test_pool().await;
    let column: Option<String> = sqlx::query_scalar(
        "SELECT COLUMN_DEFAULT FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'match_record' AND COLUMN_NAME = 'target'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(column.as_deref(), Some("1000"));
}

#[tokio::test]
async fn stores_a_match_once() {
    let pool = db::test_pool().await;
    let dan = account(&pool, "Dan").await;
    let match_ = finished(
        Some(dan),
        vec![round(Team::NorthSouth, 80, false, true, None, 0, 0)],
        false,
    );
    let recorder = HistoryRecorder::new(pool.clone());
    recorder.record(match_.clone()).await;
    recorder.record(match_).await;
    assert_eq!(stored(&pool).await, 1);
}

#[tokio::test]
async fn does_not_store_a_match_without_a_signed_in_player() {
    let pool = db::test_pool().await;
    HistoryRecorder::new(pool.clone())
        .record(finished(None, Vec::new(), false))
        .await;
    assert_eq!(stored(&pool).await, 0);
}

#[tokio::test]
async fn a_match_finished_after_deletion_is_recorded_anonymously() {
    let pool = db::test_pool().await;
    let kept = account(&pool, "Kept").await;
    let deleted = Uuid::new_v4();
    let mut match_ = finished(Some(deleted), Vec::new(), false);
    match_.seats[2].account = Some(kept);
    HistoryRecorder::new(pool.clone()).record(match_).await;
    let stored = &matches::played_by(&pool, kept).await.unwrap()[0];
    assert_eq!(stored.seats[0].account, None);
    assert_eq!(stored.seats[0].name, "Deleted player");
}

#[tokio::test]
async fn a_database_failure_never_stops_the_game() {
    let pool = db::test_pool().await;
    let ana = account(&pool, "Ana").await;
    pool.close().await;
    HistoryRecorder::new(pool)
        .record(finished(Some(ana), Vec::new(), false))
        .await;
}

#[tokio::test]
async fn a_guest_is_asked_to_sign_in_to_see_statistics() {
    let pool = db::test_pool().await;
    let (state, _) = test_state_with_clock();
    let app = router(state.with_pool(pool));
    let response = app
        .oneshot(Request::get("/api/statistics").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        body_json(response).await,
        json!({"error": "sign-in-required", "message": "Sign in to see your statistics.", "code": "sign-in-statistics", "params": {}})
    );
}

#[tokio::test]
async fn a_player_sees_only_their_own_statistics() {
    let pool = db::test_pool().await;
    let (state, clock) = test_state_with_clock();
    let app = router(state.with_pool(pool.clone()));
    let finn = account(&pool, "Finn").await;
    let gail = account(&pool, "Gail").await;
    let recorder = HistoryRecorder::new(pool.clone());
    for player in [finn, gail] {
        recorder
            .record(finished(
                Some(player),
                vec![round(Team::NorthSouth, 100, false, true, None, 150, 12)],
                false,
            ))
            .await;
    }
    let token = sessions::start(&pool, finn, clock.now()).await.unwrap();
    let request = Request::get("/api/statistics")
        .header(header::COOKIE, format!("BEELOT_SESSION={token}"))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let statistics = body_json(response).await;
    assert_eq!(statistics["overall"]["played"], 1);
    assert_eq!(statistics["overall"]["won"], 1);
    assert_eq!(statistics["recentMatches"][0]["partner"], "Luc");
    assert_eq!(statistics["recentMatches"][0]["teamScore"], 1010);
    assert_eq!(
        statistics["recentMatches"][0]["endedAt"],
        "2026-10-24T13:00:00.5Z"
    );
    assert_eq!(statistics["recentMatches"][0]["mode"], "SOLO");
    assert_eq!(statistics["contracts"]["taken"], 1);
    assert_eq!(statistics["averagePointsPerRound"], 150.0);
    assert_eq!(statistics["mistakes"]["analysedRounds"], 0);
    assert_eq!(statistics["mistakes"]["weeks"], json!([]));
}

#[tokio::test]
async fn a_match_s_score_sheet_is_read_by_its_players_alone() {
    let pool = db::test_pool().await;
    let (state, clock) = test_state_with_clock();
    let app = router(state.with_pool(pool.clone()));
    let finn = account(&pool, "Finn").await;
    let gail = account(&pool, "Gail").await;
    HistoryRecorder::new(pool.clone())
        .record(finished(
            Some(finn),
            vec![round(Team::NorthSouth, 100, false, true, None, 150, 12)],
            false,
        ))
        .await;
    let get = async |token: Option<&str>, path: String| {
        let mut request = Request::get(path);
        if let Some(token) = token {
            request = request.header(header::COOKIE, format!("BEELOT_SESSION={token}"));
        }
        let response = app
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        (response.status(), body_json(response).await)
    };
    let finns = sessions::start(&pool, finn, clock.now()).await.unwrap();
    let gails = sessions::start(&pool, gail, clock.now()).await.unwrap();
    let (_, statistics) = get(Some(&finns), "/api/statistics".into()).await;
    let id = statistics["recentMatches"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, sheet) = get(Some(&finns), format!("/api/matches/{id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sheet["rounds"][0]["taker"], "us");
    assert_eq!(sheet["rounds"][0]["contractValue"], 100);
    assert_eq!(sheet["rounds"][0]["us"], 150);
    assert_eq!(sheet["rounds"][0]["them"], 12);
    let (status, _) = get(Some(&gails), format!("/api/matches/{id}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = get(None, format!("/api/matches/{id}")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = get(Some(&finns), "/api/matches/nonsense".into()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_round_s_cards_are_shown_to_the_match_s_players_for_ninety_days() {
    let pool = db::test_pool().await;
    let (state, clock) = test_state_with_clock();
    let app = router(state.with_pool(pool.clone()));
    let finn = account(&pool, "Finn").await;
    let gail = account(&pool, "Gail").await;
    let mut played = finished(
        Some(finn),
        vec![round(Team::NorthSouth, 100, false, true, None, 150, 12)],
        false,
    );
    played.ended_at = clock.now();
    played.hands = vec![RoundHand {
        modes: Vec::new(),
        trump: Trump::Hearts,
        declarer: 1,
        direction: Direction::default(),
        tricks: vec![ReplayedTrick {
            cards: vec![SeatCard {
                seat: 1,
                card: serde_json::from_value(json!("JH")).unwrap(),
            }],
            winner: 1,
        }],
    }];
    HistoryRecorder::new(pool.clone())
        .record(played.clone())
        .await;
    let finns = sessions::start(&pool, finn, clock.now()).await.unwrap();
    let gails = sessions::start(&pool, gail, clock.now()).await.unwrap();
    let get = async |token: &str, path: String| {
        let request = Request::get(path)
            .header(header::COOKIE, format!("BEELOT_SESSION={token}"))
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        (response.status(), body_json(response).await)
    };
    let path = format!("/api/matches/{}/rounds/0", played.id);
    let (status, cards) = get(&finns, path.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cards["tricks"][0]["cards"][0]["card"], "JH");
    assert_eq!(cards["players"].as_array().unwrap().len(), 4);
    // One card is not a whole round: nothing else can be tried.
    assert_eq!(cards["whatIf"], false);
    let (_, sheet) = get(&finns, format!("/api/matches/{}", played.id)).await;
    assert_eq!(sheet["rounds"][0]["replay"], true);
    assert_eq!(get(&gails, path.clone()).await.0, StatusCode::NOT_FOUND);
    let missing = format!("/api/matches/{}/rounds/1", played.id);
    assert_eq!(get(&finns, missing).await.0, StatusCode::NOT_FOUND);
    clock.advance(time::Duration::days(91));
    let finns = sessions::start(&pool, finn, clock.now()).await.unwrap();
    assert_eq!(get(&finns, path).await.0, StatusCode::NOT_FOUND);
}

/// A whole round played by the rules, hearts as trumps: each seat plays the first card it may.
fn played_round() -> RoundHand {
    let cards: Vec<Card> = Suit::ALL
        .into_iter()
        .flat_map(|suit| Rank::ALL.into_iter().map(move |rank| Card::new(rank, suit)))
        .collect();
    let mut hands: Vec<Vec<Card>> = cards.chunks(8).map(<[Card]>::to_vec).collect();
    let (mut tricks, mut leader) = (Vec::new(), 0);
    for _ in 0..8 {
        let mut on_table = Vec::new();
        let mut played = Vec::new();
        for offset in 0..4 {
            let seat = Direction::default().next((leader + offset + 3) % 4, 4);
            let card = rules::legal_cards(&hands[seat], &on_table, Trump::Hearts)[0];
            hands[seat].retain(|held| *held != card);
            on_table.push(card);
            played.push(SeatCard { seat, card });
        }
        leader = played[rules::winning_index(&on_table, Trump::Hearts)].seat;
        tricks.push(ReplayedTrick {
            cards: played,
            winner: leader,
        });
    }
    RoundHand {
        trump: Trump::Hearts,
        declarer: 0,
        direction: Direction::default(),
        tricks,
        modes: Vec::new(),
    }
}

#[tokio::test]
async fn another_card_can_be_tried_in_a_round_of_one_s_own_match() {
    let pool = db::test_pool().await;
    let (state, clock) = test_state_with_clock();
    let app = router(state.with_pool(pool.clone()));
    let finn = account(&pool, "Finn").await;
    let gail = account(&pool, "Gail").await;
    let mut played = finished(
        Some(finn),
        vec![round(Team::NorthSouth, 100, false, true, None, 150, 12)],
        false,
    );
    played.ended_at = clock.now();
    let hand = played_round();
    let first = hand.tricks[0].cards[0];
    played.hands = vec![hand];
    HistoryRecorder::new(pool.clone())
        .record(played.clone())
        .await;
    let finns = sessions::start(&pool, finn, clock.now()).await.unwrap();
    let gails = sessions::start(&pool, gail, clock.now()).await.unwrap();
    let send = async |token: &str, method: &str, path: String, body: Body| {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(
                header::COOKIE,
                format!("BEELOT_SESSION={token}; XSRF-TOKEN=test"),
            )
            .header("X-XSRF-TOKEN", "test")
            .header(header::CONTENT_TYPE, "application/json")
            .body(body)
            .unwrap();
        app.clone().oneshot(request).await.unwrap().status()
    };
    let path = format!("/api/matches/{}/rounds/0", played.id);
    let request = Request::get(&path)
        .header(header::COOKIE, format!("BEELOT_SESSION={finns}"))
        .body(Body::empty())
        .unwrap();
    let cards = body_json(app.clone().oneshot(request).await.unwrap()).await;
    assert_eq!(cards["whatIf"], true);
    let tried = json!({"trick": 0, "position": 0, "card": first.card}).to_string();
    let what_if = format!("{path}/what-if");
    let status = send(&finns, "POST", what_if.clone(), Body::from(tried.clone())).await;
    assert_eq!(status, StatusCode::OK);
    let status = send(&gails, "POST", what_if, Body::from(tried)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_statistics_hold_the_weekly_mistakes_and_their_kinds() {
    let pool = db::test_pool().await;
    let (state, clock) = test_state_with_clock();
    let app = router(state.with_pool(pool.clone()));
    let finn = account(&pool, "Finn").await;
    let gail = account(&pool, "Gail").await;
    let card = |trick, reason| NewCard {
        trick,
        position: 0,
        points_lost: 12,
        reason,
    };
    let now = clock.now();
    let round = |account, at, cards| NewRound {
        account,
        variant: Variant::Classic,
        played_at: at,
        complete: true,
        cards,
    };
    let rounds = [
        round(
            finn,
            now - time::Duration::days(14),
            vec![card(0, CardReason::WinCheaply)],
        ),
        round(
            finn,
            now,
            vec![
                card(1, CardReason::GivePoints),
                card(2, CardReason::GivePoints),
            ],
        ),
        round(finn, now, vec![]),
        // Another player's round, and a round older than the 26 weeks shown.
        round(gail, now, vec![card(0, CardReason::LeadTrumps)]),
        round(
            finn,
            now - time::Duration::weeks(30),
            vec![card(0, CardReason::LeadTrumps)],
        ),
    ];
    for stored in &rounds {
        mistakes::insert_round(&pool, stored).await.unwrap();
    }
    let token = sessions::start(&pool, finn, clock.now()).await.unwrap();
    let request = Request::get("/api/statistics")
        .header(header::COOKIE, format!("BEELOT_SESSION={token}"))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let shown = body_json(response).await["mistakes"].clone();
    assert_eq!(shown["analysedRounds"], 3);
    let weeks = shown["weeks"].as_array().unwrap();
    assert_eq!(
        weeks.len(),
        2,
        "the week between has no rounds and no entry"
    );
    assert_eq!(
        (weeks[0]["rounds"].clone(), weeks[0]["costly"].clone()),
        (json!(1), json!(1))
    );
    assert_eq!(
        (
            weeks[1]["rounds"].clone(),
            weeks[1]["costly"].clone(),
            weeks[1]["pointsLost"].clone()
        ),
        (json!(2), json!(2), json!(24))
    );
    assert!(weeks[0]["week"].as_str().unwrap() < weeks[1]["week"].as_str().unwrap());
    assert_eq!(
        shown["kinds"],
        json!([{"reason": "GIVE_POINTS", "count": 2}, {"reason": "WIN_CHEAPLY", "count": 1}])
    );
}

/// A match of the fixture below: `account` sits at `seat` (0 is North), the others are bots.
#[allow(clippy::too_many_arguments)]
fn played(
    account: Uuid,
    seat: usize,
    rounds: Vec<RoundSummary>,
    mode: Mode,
    variant: Variant,
    difficulty: Option<Difficulty>,
    winner: Team,
    ended_at: time::OffsetDateTime,
) -> FinishedMatch {
    let mut match_ = finished(Some(account), rounds, true);
    match_.seats.swap(0, seat);
    match_.mode = mode;
    match_.variant = variant;
    match_.difficulty = difficulty;
    match_.winning_team = Some(winner);
    match_.ended_at = ended_at;
    match_
}

async fn statistics_of(app: &axum::Router, pool: &MySqlPool, player: Uuid) -> Value {
    let (_, clock) = test_state_with_clock();
    let token = sessions::start(pool, player, clock.now()).await.unwrap();
    let request = Request::get("/api/statistics")
        .header(header::COOKIE, format!("BEELOT_SESSION={token}"))
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    body_json(response).await
}

/// Pins the statistics of several matches (every seat, mode, variant and difficulty, wins and losses, coinches, capots
/// and belotes), so that how they are computed can change without their output changing.
#[tokio::test]
async fn the_statistics_of_several_matches_are_pinned() {
    let pool = db::test_pool().await;
    let (state, _) = test_state_with_clock();
    let app = router(state.with_pool(pool.clone()));
    let ana = account(&pool, "Ana").await;
    let bea = account(&pool, "Bea").await;
    let recorder = HistoryRecorder::new(pool.clone());
    let solo = Some(Difficulty::Challenging);
    let matches = [
        played(
            ana,
            0,
            vec![
                round(Team::NorthSouth, 100, false, true, None, 150, 12),
                round(
                    Team::EastWest,
                    160,
                    true,
                    false,
                    Some(Team::NorthSouth),
                    520,
                    0,
                ),
            ],
            Mode::Solo,
            Variant::Contree,
            solo,
            Team::NorthSouth,
            datetime!(2026-10-24 13:00 UTC),
        ),
        played(
            ana,
            1,
            vec![
                round(Team::NorthSouth, 90, true, true, None, 200, 40),
                round(Team::EastWest, 80, false, false, None, 10, 162),
                round(
                    Team::EastWest,
                    120,
                    true,
                    true,
                    Some(Team::EastWest),
                    0,
                    250,
                ),
            ],
            Mode::Solo,
            Variant::Classic,
            Some(Difficulty::Relaxed),
            Team::NorthSouth,
            datetime!(2026-10-25 09:30 UTC),
        ),
        played(
            ana,
            2,
            vec![round(Team::EastWest, 110, true, false, None, 300, 0)],
            Mode::Private,
            Variant::Contree,
            None,
            Team::EastWest,
            datetime!(2026-10-26 18:15 UTC),
        ),
        played(
            ana,
            3,
            vec![
                round(Team::EastWest, 100, false, true, None, 60, 102),
                round(
                    Team::NorthSouth,
                    140,
                    true,
                    false,
                    Some(Team::EastWest),
                    0,
                    330,
                ),
            ],
            Mode::Public,
            Variant::Classic,
            None,
            Team::EastWest,
            datetime!(2026-10-27 20:00 UTC),
        ),
        played(
            bea,
            0,
            vec![round(Team::NorthSouth, 100, false, true, None, 150, 12)],
            Mode::Solo,
            Variant::Contree,
            solo,
            Team::NorthSouth,
            datetime!(2026-10-28 08:00 UTC),
        ),
    ];
    for match_ in matches {
        recorder.record(match_).await;
    }
    let mut statistics = statistics_of(&app, &pool, ana).await;
    // Each recent match has the id its score sheet is asked for with (US-276); the ids differ on every run.
    for match_ in statistics["recentMatches"].as_array_mut().unwrap() {
        assert!(match_.as_object_mut().unwrap().remove("id").is_some());
    }
    assert_eq!(
        statistics,
        json!({
            "overall": {"key": "ALL", "played": 4, "won": 2, "lost": 2, "winRate": 50},
            "byVariant": [
                {"key": "CLASSIC", "played": 2, "won": 1, "lost": 1, "winRate": 50},
                {"key": "CONTREE", "played": 2, "won": 1, "lost": 1, "winRate": 50},
                {"key": "BELA", "played": 0, "won": 0, "lost": 0, "winRate": null},
                {"key": "BULGARIAN", "played": 0, "won": 0, "lost": 0, "winRate": null},
                {"key": "KLABERJASS", "played": 0, "won": 0, "lost": 0, "winRate": null},
                {"key": "KLAVERJAS", "played": 0, "won": 0, "lost": 0, "winRate": null},
                {"key": "BAZAR_BLOT", "played": 0, "won": 0, "lost": 0, "winRate": null},
                {"key": "PILOTTA", "played": 0, "won": 0, "lost": 0, "winRate": null},
                {"key": "SCHIEBER", "played": 0, "won": 0, "lost": 0, "winRate": null},
                {"key": "DIFFERENZLER", "played": 0, "won": 0, "lost": 0, "winRate": null},
            ],
            "byDifficulty": [
                {"key": "RELAXED", "played": 1, "won": 0, "lost": 1, "winRate": 0},
                {"key": "CHALLENGING", "played": 1, "won": 1, "lost": 0, "winRate": 100},
            ],
            "recentMatches": [
                {"difficulty": null, "endedAt": "2026-10-27T20:00:00Z", "mode": "PUBLIC", "opponentScore": 1010,
                 "opponents": ["Manon", "Luc"], "partner": "Camille", "target": 1000, "teamScore": 600,
                 "variant": "CLASSIC", "won": true},
                {"difficulty": null, "endedAt": "2026-10-26T18:15:00Z", "mode": "PRIVATE", "opponentScore": 600,
                 "opponents": ["Manon", "Camille"], "partner": "Luc", "target": 1000, "teamScore": 1010,
                 "variant": "CONTREE", "won": false},
                {"difficulty": "RELAXED", "endedAt": "2026-10-25T09:30:00Z", "mode": "SOLO", "opponentScore": 1010,
                 "opponents": ["Luc", "Camille"], "partner": "Manon", "target": 1000, "teamScore": 600,
                 "variant": "CLASSIC", "won": false},
                {"difficulty": "CHALLENGING", "endedAt": "2026-10-24T13:00:00Z", "mode": "SOLO", "opponentScore": 600,
                 "opponents": ["Camille", "Manon"], "partner": "Luc", "target": 1000, "teamScore": 1010,
                 "variant": "CONTREE", "won": true},
            ],
            "contracts": {
                "taken": 4, "made": 3, "coinchesByTeam": 4, "coinchesByTeamWon": 3,
                "coinchesAgainstTeam": 1, "coinchesAgainstTeamWon": 0, "capots": 3, "belotes": 3,
            },
            "rounds": 8,
            "mistakes": {"weeks": [], "kinds": [], "analysedRounds": 0, "partialRounds": 0},
            "averagePointsPerRound": 231.8,
        })
    );
}

/// 5,000 one-round matches won by `player` (North), three at a time ending at the same minute, written by the database
/// itself: far more than one page, with ties across the pages' limits.
async fn long_history(pool: &MySqlPool, player: Uuid) {
    sqlx::query(
        "INSERT INTO match_record (id, ended_at, mode, variant, difficulty, north_south_score, east_west_score, \
         winning_team, announcements, all_trumps, target) \
         SELECT UUID(), TIMESTAMP('2026-01-01 00:00:00') + INTERVAL (seq DIV 3) MINUTE, 'PRIVATE', 'CLASSIC', NULL, \
         1000, 500, 'NORTH_SOUTH', 0, 0, 1000 FROM seq_1_to_5000",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO match_seat (match_id, position, account_id, name, team, bot) \
         SELECT m.id, p.seq - 1, IF(p.seq = 1, ?, NULL), CONCAT('Seat ', p.seq), \
         IF(p.seq % 2 = 1, 'NORTH_SOUTH', 'EAST_WEST'), p.seq <> 1 FROM match_record m JOIN seq_1_to_4 p",
    )
    .bind(beelot_server::db::id(player))
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO match_round (match_id, round_index, declaring_team, trump, contract_value, coinched, \
         contract_made, capot_team, belote_team, north_south_points, east_west_points) \
         SELECT id, 0, 'NORTH_SOUTH', 'HEARTS', NULL, 0, 1, NULL, NULL, 100, 62 FROM match_record",
    )
    .execute(pool)
    .await
    .unwrap();
}

/// A long history is read a page of at most `PAGE` matches at a time, without a match skipped or read twice, even
/// where matches ended at the same moment as the last match of a page.
#[tokio::test]
async fn a_long_history_is_read_in_bounded_pages() {
    let pool = db::test_pool().await;
    let ana = account(&pool, "Ana").await;
    long_history(&pool, ana).await;
    let mut seen = std::collections::HashSet::new();
    let (mut after, mut pages) = (None, 0);
    loop {
        let page = matches::played_by_page(&pool, ana, after, matches::PAGE)
            .await
            .unwrap();
        assert!(page.len() <= matches::PAGE);
        for stored in &page {
            assert!(seen.insert(stored.id), "a match is read twice");
            assert_eq!((stored.seats.len(), stored.rounds.len()), (4, 1));
        }
        pages += 1;
        after = page.last().map(|last| (last.ended_at, last.id));
        if page.len() < matches::PAGE {
            break;
        }
    }
    assert_eq!(seen.len(), 5_000);
    assert_eq!(pages, 5_000 / matches::PAGE + 1);
    let all = matches::played_by(&pool, ana).await.unwrap();
    assert_eq!(all.len(), 5_000);
    assert!(
        all.windows(2)
            .all(|pair| pair[0].ended_at >= pair[1].ended_at)
    );
}

#[tokio::test]
async fn the_statistics_of_a_long_history_count_every_match() {
    let pool = db::test_pool().await;
    let (state, _) = test_state_with_clock();
    let app = router(state.with_pool(pool.clone()));
    let ana = account(&pool, "Ana").await;
    long_history(&pool, ana).await;
    let statistics = statistics_of(&app, &pool, ana).await;
    assert_eq!(statistics["overall"]["played"], 5_000);
    assert_eq!(statistics["overall"]["won"], 5_000);
    assert_eq!(statistics["rounds"], 5_000);
    assert_eq!(statistics["contracts"]["taken"], 5_000);
    assert_eq!(statistics["averagePointsPerRound"], 100.0);
    let recent = statistics["recentMatches"].as_array().unwrap();
    assert_eq!(recent.len(), 20);
    assert_eq!(recent[0]["endedAt"], "2026-01-02T03:46:00Z");
}

/// From the signed-in player's first request to the stored match.
#[tokio::test]
async fn a_signed_in_players_solo_match_is_stored_when_won() {
    let pool = db::test_pool().await;
    let (state, clock) = test_state_with_clock();
    let app = router(
        state
            .with_pool(pool.clone())
            .with_sink(Arc::new(HistoryRecorder::new(pool.clone()))),
    );
    let eve = account(&pool, "Eve 12").await;
    let session = sessions::start(&pool, eve, clock.now()).await.unwrap();
    let cookies = format!("BEELOT_SESSION={session}; XSRF-TOKEN={CSRF}");
    let send = |uri: String, body: Value, token: Option<String>| {
        let mut request = Request::post(uri)
            .header(header::COOKIE, &cookies)
            .header("X-XSRF-TOKEN", CSRF)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        app.clone()
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
    };
    let created = send(
        "/api/tables".into(),
        json!({"kind": "LOCAL", "variant": "CONTREE", "difficulty": "RELAXED"}),
        None,
    )
    .await
    .unwrap();
    assert_eq!(created.status(), StatusCode::CREATED);
    let created = body_json(created).await;
    let (table, token) = (
        created["tableId"].as_str().unwrap().to_owned(),
        created["playerToken"].as_str().unwrap().to_owned(),
    );
    let actions = format!("/api/tables/{table}/actions");

    let mut view = body_json(
        send(
            actions.clone(),
            json!({"type": "rematch"}),
            Some(token.clone()),
        )
        .await
        .unwrap(),
    )
    .await;
    for guard in 0.. {
        assert!(guard < 3000, "the match did not end");
        if view["match"]["complete"] == true {
            break;
        }
        let action = if view["bidding"]["complete"] != true {
            if view["bidding"]["highestBid"].as_i64().unwrap() < 160 {
                json!({"type": "contract", "value": 160, "suit": "SPADES"})
            } else {
                json!({"type": "pass"})
            }
        } else if !view["board"]["roundResult"].is_null() {
            json!({"type": "nextRound"})
        } else if view["board"]["reviewingCompletedTrick"] == true {
            json!({"type": "continueTrick"})
        } else {
            let card = &view["board"]["legalCards"][0];
            json!({"type": "card", "rank": card["rank"], "suit": card["suit"]})
        };
        let response = send(actions.clone(), action, Some(token.clone()))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        view = body_json(response).await;
    }
    let mut found = Vec::new();
    for _ in 0..200 {
        found = matches::played_by(&pool, eve).await.unwrap();
        if !found.is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(found.len(), 1, "the match is handed to the history");
    let stored = &found[0];
    assert_eq!(stored.seats[0].name, "Eve 12");
    assert_eq!(stored.mode, Mode::Solo);
    assert_eq!(
        stored.north_south_score,
        stored
            .rounds
            .iter()
            .map(|round| round.north_south_points)
            .sum::<i32>()
    );
}

#[tokio::test]
async fn a_coiffeur_match_keeps_its_variant_and_each_rounds_cell() {
    use beelot_game::coiffeur::{CoiffeurCell, CoiffeurChoice, CoiffeurPlay, Order};
    let pool = db::test_pool().await;
    let player = account(&pool, "Swiss Otter 7").await;
    let mut slalom = round(Team::NorthSouth, 0, false, true, None, 700, 0);
    slalom.contract_value = None;
    slalom.trump = Trump::BottomUp;
    slalom.multiplier = Some(7);
    slalom.coiffeur = Some(CoiffeurChoice {
        cell: CoiffeurCell::Slalom,
        play: CoiffeurPlay::Slalom {
            first: Order::BottomUp,
        },
    });
    let mut plain = round(Team::EastWest, 0, false, true, None, 0, 300);
    plain.contract_value = None;
    let mut match_ = finished(Some(player), vec![slalom, plain], false);
    match_.variant = Variant::Coiffeur;
    match_.target = 0;
    HistoryRecorder::new(pool.clone()).record(match_).await;
    let found = matches::played_by(&pool, player).await.unwrap();
    assert_eq!(found[0].variant, Variant::Coiffeur);
    assert_eq!(found[0].rounds[0].coiffeur_cell, Some(CoiffeurCell::Slalom));
    assert_eq!(found[0].rounds[0].trump, Trump::BottomUp);
    assert_eq!(found[0].rounds[1].coiffeur_cell, None);
}
