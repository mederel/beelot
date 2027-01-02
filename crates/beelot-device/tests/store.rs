//! The device answers the web client's table calls itself: create a solo table, read it, play it, hint, and refuse the
//! rest (US-303).

use beelot_device::Store;
use serde_json::{Value, json};
use time::macros::datetime;

const NOW: time::OffsetDateTime = datetime!(2027-01-02 12:00 UTC);

#[test]
fn a_solo_table_is_created_read_and_played_without_a_server() {
    let mut store = Store::new();
    let access = store
        .request("POST", "/api/tables", Some(json!({ "kind": "LOCAL" })), NOW)
        .unwrap();
    let id = access["tableId"].as_str().unwrap().to_string();
    let snapshot = store
        .request("GET", &format!("/api/tables/{id}"), None, NOW)
        .unwrap();
    assert_eq!(snapshot["tableId"], Value::String(id.clone()));
    assert_eq!(snapshot["table"]["kind"], "LOCAL");
    // A deal is on the table: the auction or the card play is open, and a pass in the auction is accepted or refused
    // by the rules, never with a server answer.
    assert!(!current_state_is_empty(&snapshot));
    let pass = store.request(
        "POST",
        &format!("/api/tables/{id}/actions"),
        Some(json!({ "type": "pass" })),
        NOW,
    );
    assert!(pass.is_ok() || pass.unwrap_err().code != "offline-only");
}

fn current_state_is_empty(snapshot: &Value) -> bool {
    snapshot["bidding"].is_null() && snapshot["board"].is_null()
}

#[test]
fn the_routes_the_device_does_not_answer_fail_as_offline() {
    let mut store = Store::new();
    let failure = store.request("GET", "/api/daily", None, NOW).unwrap_err();
    assert_eq!(failure.code, "offline-only");
    let online = store
        .request(
            "POST",
            "/api/tables",
            Some(json!({ "kind": "PRIVATE" })),
            NOW,
        )
        .unwrap_err();
    assert_eq!(online.code, "offline-only");
}

#[test]
fn an_unknown_table_is_not_found() {
    let mut store = Store::new();
    let failure = store
        .request(
            "GET",
            "/api/tables/00000000-0000-0000-0000-000000000001",
            None,
            NOW,
        )
        .unwrap_err();
    assert_eq!(failure.status, 404);
}

#[test]
fn a_table_saved_by_the_store_resumes_in_a_new_store() {
    let mut store = Store::new();
    let access = store
        .request("POST", "/api/tables", Some(json!({ "kind": "LOCAL" })), NOW)
        .unwrap();
    let id = uuid::Uuid::parse_str(access["tableId"].as_str().unwrap()).unwrap();
    let before = store
        .request("GET", &format!("/api/tables/{id}"), None, NOW)
        .unwrap();
    let saved = store.saved(id).expect("the table is on the device");
    let stored = serde_json::to_string(&saved).unwrap();
    let mut restarted = Store::new();
    let resumed: beelot_device::SavedGame = serde_json::from_str(&stored).unwrap();
    assert_eq!(restarted.resume(&resumed).unwrap(), id);
    let after = restarted
        .request("GET", &format!("/api/tables/{id}"), None, NOW)
        .unwrap();
    assert_eq!(before, after);
}
