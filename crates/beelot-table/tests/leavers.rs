//! A human whose seat a bot takes over during a public match between humans is a leaver (US-231).

use std::time::Duration;

use beelot_game::Variant;
use beelot_table::seats::Lobby;
use beelot_table::{Table, TableKind, TableSetup};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-12-04 12:00 UTC);
const DELAY: Duration = Duration::from_secs(120);

fn accounts() -> [Uuid; 4] {
    [(); 4].map(|()| Uuid::new_v4())
}

/// A table of four signed-in humans, the match begun.
fn full(kind: TableKind, variant: Variant, accounts: &[Uuid; 4]) -> Table {
    let lobby = match kind {
        TableKind::Public => Lobby::public(
            "P0".into(),
            Some(accounts[0]),
            variant,
            T0 + Duration::from_secs(60),
        ),
        _ => Lobby::private("P0".into(), Some(accounts[0]), variant),
    };
    let mut table = Table::online(Uuid::new_v4(), kind, None, lobby, TableSetup::seeded(5), T0);
    for (seat, account) in accounts.iter().enumerate().skip(1) {
        table.join(format!("P{seat}"), Some(*account), T0).unwrap();
    }
    if kind == TableKind::Private {
        for seat in 0..4 {
            table
                .apply(
                    beelot_table::Actor::Seat(seat),
                    beelot_table::Action::Ready { ready: true },
                    T0,
                )
                .unwrap();
        }
        table
            .apply(
                beelot_table::Actor::Seat(0),
                beelot_table::Action::Start {
                    fill_with_bots: false,
                },
                T0,
            )
            .unwrap();
    }
    table
}

#[test]
fn a_seat_a_bot_takes_over_in_a_public_match_is_a_leave() {
    let accounts = accounts();
    let mut table = full(TableKind::Public, Variant::Classic, &accounts);
    table.disconnect(2, T0).unwrap();
    let outcome = table
        .replace_expired_disconnections(T0 + DELAY, DELAY)
        .expect("a seat changed");
    assert_eq!(outcome.leavers.len(), 1);
    assert_eq!(outcome.leavers[0].account, accounts[2]);
    assert_eq!(outcome.leavers[0].at, T0 + DELAY);
}

#[test]
fn a_disconnection_that_ends_within_the_delay_is_not_a_leave() {
    let accounts = accounts();
    let mut table = full(TableKind::Public, Variant::Classic, &accounts);
    table.disconnect(2, T0).unwrap();
    assert!(
        table
            .replace_expired_disconnections(T0 + DELAY - Duration::from_secs(1), DELAY)
            .is_none()
    );
    table.reconnect(2).unwrap();
    assert!(
        table
            .replace_expired_disconnections(T0 + DELAY * 2, DELAY)
            .is_none()
    );
}

#[test]
fn two_leavers_of_one_match_are_both_counted() {
    let accounts = accounts();
    let mut table = full(TableKind::Public, Variant::Classic, &accounts);
    table.disconnect(1, T0).unwrap();
    table.disconnect(3, T0).unwrap();
    let outcome = table
        .replace_expired_disconnections(T0 + DELAY, DELAY)
        .unwrap();
    let mut left: Vec<Uuid> = outcome
        .leavers
        .iter()
        .map(|leaver| leaver.account)
        .collect();
    left.sort();
    let mut expected = vec![accounts[1], accounts[3]];
    expected.sort();
    assert_eq!(left, expected);
}

#[test]
fn private_tables_and_individual_matches_have_no_leavers() {
    let accounts = accounts();
    let mut private = full(TableKind::Private, Variant::Classic, &accounts);
    private.disconnect(2, T0).unwrap();
    let outcome = private
        .replace_expired_disconnections(T0 + DELAY, DELAY)
        .unwrap();
    assert!(outcome.leavers.is_empty());

    let mut individual = full(TableKind::Public, Variant::Differenzler, &accounts);
    individual.disconnect(2, T0).unwrap();
    let outcome = individual
        .replace_expired_disconnections(T0 + DELAY, DELAY)
        .unwrap();
    assert!(outcome.leavers.is_empty());
}

#[test]
fn a_table_filled_with_bots_has_no_leavers() {
    let accounts = accounts();
    let lobby = Lobby::public(
        "P0".into(),
        Some(accounts[0]),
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
    assert!(table.fill_with_bots_if_due(T0 + Duration::from_secs(60)));
    table.disconnect(0, T0).unwrap();
    let outcome = table
        .replace_expired_disconnections(T0 + DELAY, DELAY)
        .unwrap();
    assert!(outcome.leavers.is_empty());
}
