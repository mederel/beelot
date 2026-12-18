//! The file of a game for offline debugging (US-262): it replays to the same score and leaves out the accounts and the
//! names of the other humans.

use std::time::Duration;

use beelot_game::Variant;
use beelot_table::debug_file::{DebugFile, FORMAT};
use beelot_table::seats::Lobby;
use beelot_table::{Action, Actor, Table, TableKind, TableSetup};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-12-11 12:00 UTC);
const DELAY: Duration = Duration::from_secs(120);
const REVIEW: Duration = Duration::from_secs(2);

/// A public table of four signed-in humans who all left: the bots play the match to its end.
fn finished_match(variant: Variant, accounts: &[Uuid; 4]) -> Table {
    let lobby = Lobby::public(
        "Alice".into(),
        Some(accounts[0]),
        variant,
        T0 + Duration::from_secs(60),
    );
    let mut table = Table::online(
        Uuid::new_v4(),
        TableKind::Public,
        None,
        lobby,
        TableSetup::seeded(7),
        T0,
    );
    for (seat, name) in ["Bob", "Carol", "Dave"].into_iter().enumerate() {
        table
            .join(name.into(), Some(accounts[seat + 1]), T0)
            .unwrap();
    }
    for seat in 0..4 {
        table.disconnect(seat, T0).unwrap();
    }
    table
        .replace_expired_disconnections(T0 + DELAY, DELAY)
        .expect("the bots took the seats");
    let mut now = T0 + DELAY;
    for _ in 0..5000 {
        if table.match_score().is_some_and(|score| score.complete()) {
            break;
        }
        now += REVIEW * 2;
        table.tick(now, DELAY, REVIEW);
        // The rounds wait for a player to ask for the next one.
        let _ = table.apply(Actor::Seat(0), Action::NextRound, now);
    }
    assert!(
        table.match_score().is_some_and(|score| score.complete()),
        "the bots finish the match"
    );
    table
}

#[test]
fn the_file_replays_to_the_same_score_whatever_the_variant() {
    for variant in [Variant::Classic, Variant::Klaverjas] {
        let accounts = [(); 4].map(|()| Uuid::new_v4());
        let table = finished_match(variant, &accounts);
        let file = DebugFile::of(&table, Some(0), T0, "1.0.0");
        assert_eq!(file.format, FORMAT);
        assert!(file.table.finished);
        assert!(!file.summary.deals.is_empty());

        // Through the text of the file, as a developer reads it.
        let text = serde_json::to_string(&file).unwrap();
        let read: DebugFile = serde_json::from_str(&text).unwrap();
        let replayed = read.check().unwrap();
        assert_eq!(replayed.match_score(), table.match_score());
    }
}

#[test]
fn the_file_holds_no_account_and_renames_the_other_humans() {
    let accounts = [(); 4].map(|()| Uuid::new_v4());
    let table = finished_match(Variant::Classic, &accounts);
    let text = serde_json::to_string(&DebugFile::of(&table, Some(0), T0, "1.0.0")).unwrap();
    for account in accounts {
        assert!(
            !text.contains(&account.to_string()),
            "an account id is in the file"
        );
    }
    assert!(text.contains("Alice"), "the downloader keeps their name");
    for name in ["Bob", "Carol", "Dave"] {
        assert!(!text.contains(name), "{name} is in the file");
    }
    assert!(text.contains("Player 2") && text.contains("Player 3") && text.contains("Player 4"));
}

#[test]
fn a_changed_summary_or_an_unknown_format_is_refused() {
    let accounts = [(); 4].map(|()| Uuid::new_v4());
    let table = finished_match(Variant::Classic, &accounts);
    let file = DebugFile::of(&table, Some(0), T0, "1.0.0");

    let mut changed = file.clone();
    changed.summary.deals.pop();
    assert!(changed.check().is_err());

    let mut other = file;
    other.format = "beelot-debug-9".into();
    assert!(other.check().is_err());
}

#[test]
fn every_deal_shows_all_its_tricks() {
    // The last trick is played by the board, not by a player: the file must still show its four cards (issues #690
    // and #697).
    for variant in [Variant::Contree, Variant::Klaverjas] {
        let accounts = [(); 4].map(|()| Uuid::new_v4());
        let table = finished_match(variant, &accounts);
        let file = DebugFile::of(&table, Some(0), T0, "1.0.0");
        assert!(!file.summary.deals.is_empty());
        for (number, deal) in file.summary.deals.iter().enumerate() {
            let sizes: Vec<usize> = deal.tricks.iter().map(Vec::len).collect();
            assert_eq!(
                sizes,
                vec![4; 8],
                "{variant:?}: the tricks of deal {number}"
            );
        }
        file.check().unwrap();
    }
}
