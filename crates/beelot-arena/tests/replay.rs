//! Replaying the debug file of a game (US-262).

use std::time::Duration;

use beelot_arena::replay::{read, report};
use beelot_game::Variant;
use beelot_table::seats::Lobby;
use beelot_table::{Action, Actor, DebugFile, Table, TableKind, TableSetup};
use time::macros::datetime;
use uuid::Uuid;

const T0: time::OffsetDateTime = datetime!(2026-12-11 12:00 UTC);

/// The file of a short game: two rounds played by bots.
fn file() -> String {
    let delay = Duration::from_secs(120);
    let review = Duration::from_secs(2);
    let lobby = Lobby::public("Ana".into(), None, Variant::Classic, T0 + delay);
    let mut table = Table::online(
        Uuid::new_v4(),
        TableKind::Public,
        None,
        lobby,
        TableSetup::seeded(3),
        T0,
    );
    for name in ["Ben", "Cal", "Dan"] {
        table.join(name.into(), None, T0).unwrap();
    }
    for seat in 0..4 {
        table.disconnect(seat, T0).unwrap();
    }
    table.replace_expired_disconnections(T0 + delay, delay);
    let mut now = T0 + delay;
    for _ in 0..400 {
        now += review * 2;
        table.tick(now, delay, review);
        let _ = table.apply(Actor::Seat(0), Action::NextRound, now);
    }
    serde_json::to_string(&DebugFile::of(&table, Some(0), T0, "test")).unwrap()
}

#[test]
fn a_file_replays_and_the_report_tells_the_deals_and_the_score() {
    let text = file();
    let report = report(&read(&text).unwrap(), None, true).unwrap();
    assert!(report.contains("Deal 1: dealer"), "{report}");
    assert!(report.contains("trick 1:"), "{report}");
    assert!(report.contains("Score: North–South"), "{report}");
    assert!(report.contains("Check: the file replays"), "{report}");
    assert!(!report.contains("Ben"), "{report}");
}

#[test]
fn replaying_until_a_version_stops_there() {
    let file = read(&file()).unwrap();
    let all = report(&file, None, false).unwrap();
    let early = report(&file, Some(3), false).unwrap();
    assert!(early.len() < all.len());
}

#[test]
fn a_changed_summary_fails_the_check_and_another_format_is_refused() {
    let text = file();
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["summary"]["deals"][0]["seed"] = serde_json::json!(1);
    let changed = read(&value.to_string()).unwrap();
    assert!(report(&changed, None, true).is_err());
    // Without the check, the file still replays.
    assert!(report(&changed, None, false).is_ok());

    value["format"] = serde_json::json!("beelot-debug-9");
    assert!(
        read(&value.to_string())
            .unwrap_err()
            .contains("beelot-debug-9")
    );
    assert!(read("{}").is_err());
    assert!(read("nope").is_err());
}
