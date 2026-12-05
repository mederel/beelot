//! A player whose seat a bot took over gets it back at the next trick or deal (US-233).

use std::time::Duration;

use beelot_game::Variant;
use beelot_table::seats::{Connection, Lobby};
use beelot_table::{Table, TableKind, TableSetup};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-12-05 12:00 UTC);
const DELAY: Duration = Duration::from_secs(120);
const REVIEW: Duration = Duration::from_secs(2);

/// A public table of four humans, the match begun, in which every player left and the bots took the four seats: the
/// bots play until a trick is shown.
fn bots_playing() -> Table {
    let lobby = Lobby::public(
        "P0".into(),
        Some(Uuid::new_v4()),
        Variant::Classic,
        T0 + Duration::from_secs(60),
    );
    let mut table = Table::online(
        Uuid::new_v4(),
        TableKind::Public,
        None,
        lobby,
        TableSetup::seeded(5),
        T0,
    );
    for seat in 1..4 {
        table
            .join(format!("P{seat}"), Some(Uuid::new_v4()), T0)
            .unwrap();
    }
    for seat in 0..4 {
        table.disconnect(seat, T0).unwrap();
    }
    table
        .replace_expired_disconnections(T0 + DELAY, DELAY)
        .expect("the seats changed");
    table
}

fn connection(table: &Table, seat: usize) -> Connection {
    table.lobby().seat(seat).unwrap().connection
}

#[test]
fn a_player_who_comes_back_waits_for_the_next_trick() {
    let now = T0 + DELAY;
    let mut table = bots_playing();
    assert_eq!(connection(&table, 2), Connection::BotTakeover);
    assert_eq!(table.handovers(now).len(), 4, "every takeover is announced");

    table.reconnect(2).expect("a player may ask for the seat");
    assert_eq!(
        connection(&table, 2),
        Connection::BotTakeover,
        "the bot plays on until the trick is over"
    );
    assert!(table.lobby().seat(2).unwrap().takeback);

    let later = now + REVIEW * 2;
    table.tick(later, DELAY, REVIEW);
    let seat = table.lobby().seat(2).unwrap();
    assert_eq!(seat.connection, Connection::Connected);
    assert!(!seat.takeback);
    assert!(
        table
            .handovers(later)
            .iter()
            .any(|handover| handover.position == 2 && !handover.to_bot),
        "the takeback is announced"
    );
    assert_eq!(
        connection(&table, 1),
        Connection::BotTakeover,
        "the others stay with their bots"
    );
}

#[test]
fn a_player_who_leaves_again_no_longer_waits() {
    let mut table = bots_playing();
    table.reconnect(2).unwrap();
    table.disconnect(2, T0 + DELAY).unwrap();
    assert!(!table.lobby().seat(2).unwrap().takeback);
    table.tick(T0 + DELAY + REVIEW * 2, DELAY, REVIEW);
    assert_eq!(connection(&table, 2), Connection::BotTakeover);
}

#[test]
fn a_seat_released_for_good_cannot_be_taken_back() {
    let mut table = bots_playing();
    let account = table.lobby().seat(2).unwrap().account.unwrap();
    table.forget_accounts(|forgotten| forgotten == account);
    assert!(table.lobby().seat(2).unwrap().account.is_none());
    // A bot's own seat is never a player's.
    let mut lobby = Lobby::private("A".into(), None, Variant::Classic);
    lobby.join("B".into(), None).unwrap();
    lobby.hand_to_bot(1, "Luc").unwrap();
    assert!(lobby.reconnect(1).is_err());
}

#[test]
fn a_handover_is_announced_for_a_while() {
    let table = bots_playing();
    let now = T0 + DELAY;
    assert!(!table.handovers(now).is_empty());
    assert!(table.handovers(now + Duration::from_secs(31)).is_empty());
}

#[test]
fn a_table_replayed_from_its_events_gives_the_seat_back_too() {
    let mut table = bots_playing();
    table.reconnect(2).unwrap();
    table.tick(T0 + DELAY + REVIEW * 2, DELAY, REVIEW);
    let origin = table.origin().clone();
    let replayed = Table::replay(&origin, TableSetup::seeded(5), table.entries()).unwrap();
    assert_eq!(connection(&replayed, 2), Connection::Connected);
    assert_eq!(connection(&replayed, 1), Connection::BotTakeover);
}
