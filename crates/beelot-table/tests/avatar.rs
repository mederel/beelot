//! A player's avatar (US-235) goes through the table as an action and an event, so a replay of the log gives it back.

use beelot_game::Variant;
use beelot_table::seats::Lobby;
use beelot_table::{Action, Actor, Table, TableKind, TableSetup};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-12-07 12:00 UTC);

fn table() -> Table {
    let lobby = Lobby::private("Ana".into(), None, Variant::Classic);
    Table::online(
        Uuid::new_v4(),
        TableKind::Private,
        Some("ABCD".into()),
        lobby,
        TableSetup::seeded(3),
        T0,
    )
}

fn avatar_of(table: &Table, seat: usize) -> Option<String> {
    table.lobby().seat(seat).unwrap().avatar.clone()
}

#[test]
fn the_avatar_action_sets_changes_and_removes_the_avatar() {
    let mut table = table();
    let act = |table: &mut Table, avatar: Option<&str>| {
        table.apply(
            Actor::Seat(0),
            Action::Avatar {
                avatar: avatar.map(str::to_owned),
            },
            T0,
        )
    };
    act(&mut table, Some("owl")).unwrap();
    assert_eq!(avatar_of(&table, 0).as_deref(), Some("owl"));
    act(&mut table, Some("bee")).unwrap();
    assert_eq!(avatar_of(&table, 0).as_deref(), Some("bee"));
    assert!(act(&mut table, Some("dragon")).is_err());
    assert_eq!(avatar_of(&table, 0).as_deref(), Some("bee"));
    act(&mut table, None).unwrap();
    assert_eq!(avatar_of(&table, 0), None);
}

#[test]
fn a_spectator_has_no_avatar_to_set() {
    let mut table = table();
    let answer = table.apply(
        Actor::Spectator,
        Action::Avatar {
            avatar: Some("fox".into()),
        },
        T0,
    );
    assert!(answer.is_err());
}

#[test]
fn the_action_is_read_from_json() {
    let action: Action = serde_json::from_str(r#"{"type":"avatar","avatar":"cat"}"#).unwrap();
    assert_eq!(
        action,
        Action::Avatar {
            avatar: Some("cat".into())
        }
    );
    let none: Action = serde_json::from_str(r#"{"type":"avatar","avatar":null}"#).unwrap();
    assert_eq!(none, Action::Avatar { avatar: None });
}
