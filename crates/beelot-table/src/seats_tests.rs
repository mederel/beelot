//! Ports `PrivateTableTest` and `PublicTableTest` (game package), and the name rules of `PassAndPlayServiceTest`.

use std::time::Duration;

use beelot_game::card::{ClassicRules, KlaverjasRules, PilottaRules, Variant};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

use super::*;
use crate::Refusal;

const T0: OffsetDateTime = datetime!(2026-10-17 12:00 UTC);

fn refusal<T: std::fmt::Debug>(result: Result<T, Refusal>) -> String {
    match result.expect_err("a refusal") {
        Refusal::Conflict { message, .. } => message.english().to_owned(),
        other => panic!("not a conflict: {other:?}"),
    }
}

fn private_table() -> Lobby {
    Lobby::private("Ana".into(), None, Variant::Classic)
}

fn public_table() -> Lobby {
    Lobby::public(
        "Ana".into(),
        None,
        Variant::Classic,
        T0 + Duration::from_secs(60),
    )
}

fn seat_three_more(table: &mut Lobby) -> [usize; 3] {
    [
        table.join("Ben".into(), None).unwrap(),
        table.join("Chloe".into(), None).unwrap(),
        table.join("David".into(), None).unwrap(),
    ]
}

fn names(table: &Lobby) -> Vec<&str> {
    table
        .occupied()
        .map(|(_, seat)| seat.name.as_str())
        .collect()
}

// PrivateTableTest

#[test]
fn a_fifth_player_cannot_join_a_full_table() {
    let mut table = private_table();
    seat_three_more(&mut table);
    assert_eq!(
        refusal(table.join("Eve".into(), None)),
        "This table is full."
    );
    assert_eq!(table.occupied().count(), 4);
}

#[test]
fn nobody_joins_or_leaves_once_the_game_has_started() {
    let mut table = private_table();
    table.set_ready(0, true).unwrap();
    table.start_with_bots(0).unwrap();
    assert_eq!(
        refusal(table.join("Eve".into(), None)),
        "This table has already started."
    );
    assert_eq!(
        refusal(table.choose_seat(0, 1)),
        "This table has already started."
    );
    assert_eq!(
        refusal(table.set_ready(0, false)),
        "This table has already started."
    );
    assert_eq!(refusal(table.leave(0)), "This table has already started.");
}

#[test]
fn the_owner_starts_only_with_four_ready_players() {
    let mut table = private_table();
    let others = seat_three_more(&mut table);
    table.set_ready(0, true).unwrap();
    table.set_ready(others[0], true).unwrap();
    table.set_ready(others[1], true).unwrap();
    assert_eq!(
        refusal(table.start(others[0])),
        "Only the table owner can start the game."
    );
    assert_eq!(
        refusal(table.start(0)),
        "Four ready players are required to start the game."
    );
    table.set_ready(others[2], true).unwrap();
    table.start(0).unwrap();
    assert_eq!(table.status(), Status::InProgress);
    assert_eq!(refusal(table.start(0)), "This table has already started.");
}

#[test]
fn a_player_moves_only_to_a_seat_that_exists() {
    let mut table = private_table();
    assert_eq!(
        refusal(table.choose_seat(0, usize::MAX)),
        "That seat does not exist."
    );
    assert_eq!(
        refusal(table.choose_seat(0, 4)),
        "That seat does not exist."
    );
    assert_eq!(table.choose_seat(0, 0).unwrap(), 0);
    assert_eq!(table.choose_seat(0, 2).unwrap(), 2);
    assert!(table.seat(0).is_none());
    assert_eq!(table.seat(2).unwrap().name, "Ana");
    assert_eq!(table.owner(), 2, "the owner moves with their seat");
}

#[test]
fn a_seat_that_is_taken_cannot_be_chosen() {
    let mut table = private_table();
    let ben = table.join("Ben".into(), None).unwrap();
    assert_eq!(refusal(table.choose_seat(0, ben)), "That seat is taken.");
}

#[test]
fn an_empty_seat_is_not_seated() {
    let mut table = private_table();
    assert_eq!(
        refusal(table.set_ready(3, true)),
        "You are not seated at this table."
    );
}

#[test]
fn seats_are_assigned_at_public_tables() {
    let mut table = public_table();
    assert_eq!(
        refusal(table.choose_seat(0, 2)),
        "Seats are assigned at public tables."
    );
}

#[test]
fn only_the_owner_sets_the_turn_timer_to_none_30_or_60_seconds_before_the_start() {
    let mut table = private_table();
    let guest = table.join("Ben".into(), None).unwrap();
    assert_eq!(
        refusal(table.set_turn_timer(guest, 30)),
        "Only the table owner can change the turn timer."
    );
    assert_eq!(
        refusal(table.set_turn_timer(0, 45)),
        "Choose no timer, 30 seconds, or 60 seconds."
    );
    table.set_turn_timer(0, 60).unwrap();
    assert_eq!(table.turn_timer_seconds(), 60);
    table.set_turn_timer(0, 0).unwrap();
    assert_eq!(table.turn_timer_seconds(), 0);

    table.set_ready(0, true).unwrap();
    table.set_ready(guest, true).unwrap();
    table.start_with_bots(0).unwrap();
    assert_eq!(
        refusal(table.set_turn_timer(0, 30)),
        "The turn timer cannot change after the game starts."
    );
}

#[test]
fn only_the_owner_of_a_private_table_turns_announcements_off_before_the_start() {
    let mut table = private_table();
    let guest = table.join("Ben".into(), None).unwrap();
    assert_eq!(
        refusal(table.set_announcements(guest, false)),
        "Only the table owner can change announcements."
    );
    table.set_announcements(0, false).unwrap();
    assert!(!table.announcements());
    table.set_ready(0, true).unwrap();
    table.set_ready(guest, true).unwrap();
    table.start_with_bots(0).unwrap();
    assert_eq!(
        refusal(table.set_announcements(0, true)),
        "Announcements cannot change after the game starts."
    );
    assert_eq!(
        refusal(public_table().set_announcements(0, false)),
        "Public tables always play with announcements."
    );
}

#[test]
fn a_contree_table_defaults_to_2000_points_and_a_classic_one_to_1000() {
    // Private and public (matchmaking) tables alike (US-130).
    let private = |variant| Lobby::private("Ana".into(), None, variant);
    let public = |variant| Lobby::public("Ana".into(), None, variant, T0 + Duration::from_secs(60));
    assert_eq!(private(Variant::Classic).target(), 1_000);
    assert_eq!(private(Variant::Contree).target(), 2_000);
    assert_eq!(public(Variant::Classic).target(), 1_000);
    assert_eq!(public(Variant::Contree).target(), 2_000);
    // Bazar Blot is scored in tens: 301, on a public table too (US-216).
    assert_eq!(private(Variant::BazarBlot).target(), 301);
    assert_eq!(public(Variant::BazarBlot).target(), 301);
    assert_eq!(private(Variant::Pilotta).target(), 351);
    assert_eq!(public(Variant::Pilotta).target(), 351);
}

#[test]
fn only_the_owner_of_a_private_table_chooses_the_match_target_before_the_start() {
    let mut table = private_table();
    assert_eq!(table.target(), 1_000);
    let guest = table.join("Ben".into(), None).unwrap();
    assert_eq!(
        refusal(table.set_target(guest, 500)),
        "Only the table owner can change the match target."
    );
    assert_eq!(
        refusal(table.set_target(0, 750)),
        "The match target must be 500, 1,000, 1,500 or 2,000 points."
    );
    table.set_target(0, 1_500).unwrap();
    assert_eq!(table.target(), 1_500);
    table.set_ready(0, true).unwrap();
    table.set_ready(guest, true).unwrap();
    table.start_with_bots(0).unwrap();
    assert_eq!(
        refusal(table.set_target(0, 2_000)),
        "The match target cannot change after the game starts."
    );
    assert_eq!(
        refusal(public_table().set_target(0, 500)),
        "Public tables always play to 1,000 points."
    );
}

#[test]
fn only_the_owner_of_a_private_table_turns_all_trumps_off_before_the_start() {
    let mut table = Lobby::private("Ana".into(), None, Variant::Contree);
    assert!(table.all_trumps());
    let guest = table.join("Ben".into(), None).unwrap();
    assert_eq!(
        refusal(table.set_all_trumps(guest, false)),
        "Only the table owner can change tout-atout and sans-atout."
    );
    table.set_all_trumps(0, false).unwrap();
    assert!(!table.all_trumps());
    table.set_ready(0, true).unwrap();
    table.set_ready(guest, true).unwrap();
    table.start_with_bots(0).unwrap();
    assert_eq!(
        refusal(table.set_all_trumps(0, true)),
        "Tout-atout and sans-atout cannot change after the game starts."
    );
    assert_eq!(
        refusal(public_table().set_all_trumps(0, false)),
        "Public tables always play with tout-atout and sans-atout."
    );
}

#[test]
fn only_contree_plays_all_trumps() {
    let seats = || local_seats(None).unwrap();
    assert!(Lobby::local(seats(), Variant::Contree, true, true, 1_000).all_trumps());
    assert!(!Lobby::local(seats(), Variant::Contree, true, false, 1_000).all_trumps());
    assert!(!Lobby::local(seats(), Variant::Classic, true, true, 1_000).all_trumps());
}

#[test]
fn only_the_owner_of_a_private_table_chooses_the_klaverjas_rules_before_the_start() {
    let mut table = Lobby::private("Ana".into(), None, Variant::Klaverjas);
    assert_eq!(table.klaverjas_rules(), KlaverjasRules::Amsterdams);
    let guest = table.join("Ben".into(), None).unwrap();
    assert_eq!(
        refusal(table.set_klaverjas_rules(guest, KlaverjasRules::Rotterdams)),
        "Only the table owner can change the Klaverjas rules."
    );
    table
        .set_klaverjas_rules(0, KlaverjasRules::Rotterdams)
        .unwrap();
    assert_eq!(table.klaverjas_rules(), KlaverjasRules::Rotterdams);
    table.set_ready(0, true).unwrap();
    table.set_ready(guest, true).unwrap();
    table.start_with_bots(0).unwrap();
    assert_eq!(
        refusal(table.set_klaverjas_rules(0, KlaverjasRules::Amsterdams)),
        "The Klaverjas rules cannot change after the game starts."
    );
    assert_eq!(
        refusal(public_table().set_klaverjas_rules(0, KlaverjasRules::Rotterdams)),
        "Public tables always play Klaverjas with the Amsterdam rules."
    );
}

#[test]
fn only_klaverjas_plays_the_rotterdam_rules() {
    let seats = || local_seats(None).unwrap();
    let klaverjas = Lobby::local(seats(), Variant::Klaverjas, false, false, 1_500);
    assert_eq!(klaverjas.klaverjas_rules(), KlaverjasRules::Amsterdams);
    let rotterdams = klaverjas.with_klaverjas_rules(KlaverjasRules::Rotterdams);
    assert_eq!(rotterdams.klaverjas_rules(), KlaverjasRules::Rotterdams);
    let classic = Lobby::local(seats(), Variant::Classic, true, false, 1_000)
        .with_klaverjas_rules(KlaverjasRules::Rotterdams);
    assert_eq!(classic.klaverjas_rules(), KlaverjasRules::Amsterdams);
}

#[test]
fn only_the_owner_of_a_private_table_chooses_the_pilotta_rules_before_the_start() {
    let mut table = Lobby::private("Ana".into(), None, Variant::Pilotta);
    assert_eq!(table.pilotta_rules(), PilottaRules::Pilotta);
    let guest = table.join("Ben".into(), None).unwrap();
    assert_eq!(
        refusal(table.set_pilotta_rules(guest, PilottaRules::Vida)),
        "Only the table owner can change the Pilotta rules."
    );
    table.set_pilotta_rules(0, PilottaRules::Vida).unwrap();
    assert_eq!(table.pilotta_rules(), PilottaRules::Vida);
    assert_eq!(
        refusal(table.set_target(0, 1_000)),
        "The match target must be 101, 151, 201, 251, 301, 351 or 401 points."
    );
    table.set_target(0, 251).unwrap();
    table.set_ready(0, true).unwrap();
    table.set_ready(guest, true).unwrap();
    table.start_with_bots(0).unwrap();
    assert_eq!(
        refusal(table.set_pilotta_rules(0, PilottaRules::Pilotta)),
        "The Pilotta rules cannot change after the game starts."
    );
    assert_eq!(
        refusal(public_table().set_pilotta_rules(0, PilottaRules::Vida)),
        "Public tables always play Pilotta with the Cypriot rules."
    );
    let classic = Lobby::local(
        local_seats(None).unwrap(),
        Variant::Classic,
        true,
        false,
        1_000,
    )
    .with_pilotta_rules(PilottaRules::Vida);
    assert_eq!(classic.pilotta_rules(), PilottaRules::Pilotta);
}

#[test]
fn only_the_owner_of_a_private_table_chooses_the_classic_rules_before_the_start() {
    let mut table = Lobby::private("Ana".into(), None, Variant::Classic);
    assert_eq!(table.classic_rules(), ClassicRules::default());
    let guest = table.join("Ben".into(), None).unwrap();
    assert_eq!(
        refusal(table.set_classic_rules(guest, ClassicRules::moroccan())),
        "Only the table owner can change the Classic rules."
    );
    table
        .set_classic_rules(0, ClassicRules::moroccan())
        .unwrap();
    assert_eq!(table.classic_rules(), ClassicRules::moroccan());
    table.set_ready(0, true).unwrap();
    table.set_ready(guest, true).unwrap();
    table.start_with_bots(0).unwrap();
    assert_eq!(
        refusal(table.set_classic_rules(0, ClassicRules::default())),
        "The Classic rules cannot change after the game starts."
    );
    assert_eq!(
        refusal(public_table().set_classic_rules(0, ClassicRules::moroccan())),
        "Public tables always play Classic Belote with the classic rules."
    );
}

#[test]
fn only_classic_plays_the_moroccan_rules() {
    let seats = || local_seats(None).unwrap();
    let classic = Lobby::local(seats(), Variant::Classic, true, false, 1_000);
    assert_eq!(classic.classic_rules(), ClassicRules::default());
    let moroccan = classic.with_classic_rules(ClassicRules::moroccan());
    assert_eq!(moroccan.classic_rules(), ClassicRules::moroccan());
    let contree = Lobby::local(seats(), Variant::Contree, true, true, 2_000)
        .with_classic_rules(ClassicRules::moroccan());
    assert_eq!(contree.classic_rules(), ClassicRules::default());
}

#[test]
fn a_table_stored_before_the_classic_rules_plays_the_classic_ones() {
    let mut table = Lobby::private("Ana".into(), None, Variant::Classic);
    table
        .set_classic_rules(0, ClassicRules::moroccan())
        .unwrap();
    let mut stored = serde_json::to_value(&table).unwrap();
    let fields = stored.as_object_mut().unwrap();
    assert!(fields.remove("classic_rules").is_some());
    let read: Lobby = serde_json::from_value(stored).unwrap();
    assert_eq!(read.classic_rules(), ClassicRules::default());
}

#[test]
fn a_table_stored_before_the_klaverjas_rules_plays_the_amsterdam_ones() {
    let mut table = Lobby::private("Ana".into(), None, Variant::Klaverjas);
    table
        .set_klaverjas_rules(0, KlaverjasRules::Rotterdams)
        .unwrap();
    let mut stored = serde_json::to_value(&table).unwrap();
    let fields = stored.as_object_mut().unwrap();
    assert!(fields.remove("klaverjas_rules").is_some());
    let read: Lobby = serde_json::from_value(stored).unwrap();
    assert_eq!(read.klaverjas_rules(), KlaverjasRules::Amsterdams);
}

#[test]
fn a_seat_a_bot_has_taken_over_stays_with_the_bot() {
    let mut table = private_table();
    let guest = table.join("Ben".into(), None).unwrap();
    table.hand_to_bot(guest, "Luc").unwrap();
    table.disconnect(guest, T0).unwrap();
    assert_eq!(
        table.seat(guest).unwrap().connection,
        Connection::BotTakeover
    );
    assert_eq!(table.seat(guest).unwrap().name, "Luc");
    assert_eq!(
        refusal(table.reconnect(guest)),
        "A bot has taken over this seat for the rest of the match."
    );
}

#[test]
fn a_disconnected_seat_goes_to_a_bot_once_the_timeout_passes() {
    let mut table = private_table();
    let guest = table.join("Ben".into(), None).unwrap();
    table.disconnect(guest, T0).unwrap();
    assert_eq!(
        table.seat(guest).unwrap().connection,
        Connection::Disconnected { since: T0 }
    );

    let timeout = Duration::from_secs(120);
    table.replace_expired_disconnections(T0 + Duration::from_secs(119), timeout);
    assert!(matches!(
        table.seat(guest).unwrap().connection,
        Connection::Disconnected { .. }
    ));
    table.reconnect(guest).unwrap();
    assert_eq!(table.seat(guest).unwrap().connection, Connection::Connected);

    table.disconnect(guest, T0).unwrap();
    table.replace_expired_disconnections(T0 + timeout, timeout);
    assert_eq!(
        table.seat(guest).unwrap().connection,
        Connection::BotTakeover
    );
    assert_eq!(table.seat(0).unwrap().connection, Connection::Connected);
}

// PublicTableTest

#[test]
fn public_table_has_a_bot_fill_deadline() {
    let table = public_table();
    assert!(table.is_public());
    assert_eq!(table.bot_fill_at(), Some(T0 + Duration::from_secs(60)));
    assert_eq!(table.status(), Status::WaitingForPlayers);
}

#[test]
fn fourth_join_starts_a_public_table() {
    let mut table = public_table();
    table.join("Benoit".into(), None).unwrap();
    table.join("Chloe".into(), None).unwrap();
    assert_eq!(table.status(), Status::WaitingForPlayers);
    table.join("David".into(), None).unwrap();
    assert_eq!(table.status(), Status::InProgress);
    assert_eq!(table.occupied().count(), 4);
    assert!(table.occupied().all(|(_, seat)| seat.ready));
}

#[test]
fn fourth_join_does_not_start_a_private_table() {
    let mut table = private_table();
    seat_three_more(&mut table);
    assert_eq!(table.status(), Status::WaitingForPlayers);
    assert!(!table.is_public());
    assert_eq!(table.bot_fill_at(), None);
}

#[test]
fn leave_frees_the_seat_and_transfers_ownership() {
    let mut table = public_table();
    let joiner = table.join("Benoit".into(), None).unwrap();
    table.leave(0).unwrap();
    assert_eq!(table.occupied().count(), 1);
    assert_eq!(table.owner(), joiner);
    assert!(!table.is_empty());
    table.leave(joiner).unwrap();
    assert!(table.is_empty());
}

#[test]
fn leave_after_start_fails() {
    let mut table = public_table();
    seat_three_more(&mut table);
    assert!(table.leave(0).is_err());
}

#[test]
fn leave_unknown_player_fails() {
    assert_eq!(
        refusal(public_table().leave(2)),
        "You are not seated at this table."
    );
}

#[test]
fn fill_with_bots_waits_for_the_deadline() {
    let mut table = public_table();
    table.join("Benoit".into(), None).unwrap();
    assert!(!table.fill_with_bots_if_due(T0 + Duration::from_secs(59)));
    assert_eq!(table.status(), Status::WaitingForPlayers);

    assert!(table.fill_with_bots_if_due(T0 + Duration::from_secs(60)));
    assert_eq!(table.status(), Status::InProgress);
    assert_eq!(names(&table), ["Ana", "Benoit", "Camille", "Luc"]);
    for position in [2, 3] {
        let seat = table.seat(position).unwrap();
        assert_eq!(seat.connection, Connection::BotTakeover);
        assert_eq!(seat.kind, SeatKind::Bot);
    }
    assert!(table.occupied().all(|(_, seat)| seat.ready));
    assert!(!table.fill_with_bots_if_due(T0 + Duration::from_secs(61)));
}

#[test]
fn an_emptied_table_is_closed() {
    let mut table = public_table();
    table.leave(0).unwrap();
    assert_eq!(
        refusal(table.join("Benoit".into(), None)),
        "This table does not exist."
    );
    assert!(!table.fill_with_bots_if_due(T0 + Duration::from_secs(3600)));
    assert!(table.is_empty());
}

#[test]
fn fill_with_bots_ignores_private_and_started_tables() {
    let mut private = private_table();
    assert!(!private.fill_with_bots_if_due(T0 + Duration::from_secs(3600)));

    let mut table = public_table();
    seat_three_more(&mut table);
    assert!(!table.fill_with_bots_if_due(T0 + Duration::from_secs(3600)));
    assert_eq!(table.occupied().count(), 4);
}

#[test]
fn start_with_bots_seats_bots_in_the_empty_seats() {
    let mut table = private_table();
    table.choose_seat(0, 1).unwrap();
    let ben = table.join("Ben".into(), None).unwrap();
    assert_eq!(ben, 0);
    assert_eq!(
        refusal(table.start_with_bots(1)),
        "Every seated player must be ready to start with bots."
    );
    table.set_ready(0, true).unwrap();
    table.set_ready(1, true).unwrap();
    table.start_with_bots(1).unwrap();
    assert_eq!(names(&table), ["Ben", "Ana", "Camille", "Luc"]);
}

#[test]
fn seats_keep_their_account() {
    let account = Uuid::new_v4();
    let mut table = Lobby::private("Ana".into(), Some(account), Variant::Contree);
    let ben = table.join("Ben".into(), None).unwrap();
    assert_eq!(table.seat(0).unwrap().account, Some(account));
    assert_eq!(table.seat(ben).unwrap().account, None);
    assert_eq!(table.variant(), Variant::Contree);
}

// Names (PrivateTableService.requiredName, PassAndPlayServiceTest)

#[test]
fn a_player_name_is_trimmed_and_required() {
    assert_eq!(required_name("  Ana ").unwrap(), "Ana");
    assert_eq!(refusal(required_name("   ")), "Enter a player name.");
    assert_eq!(refusal(required_name("")), "Enter a player name.");
    assert_eq!(required_name(&"é".repeat(30)).unwrap(), "é".repeat(30));
    assert_eq!(
        refusal(required_name(&"B".repeat(31))),
        "Player names are limited to 30 characters."
    );
}

fn local_names(seats: &[Option<&str>]) -> Result<[Seat; 4], Refusal> {
    let seats: Vec<Option<String>> = seats.iter().map(|name| name.map(str::to_owned)).collect();
    local_seats(Some(&seats))
}

#[test]
fn a_solo_table_seats_you_and_three_bots() {
    let seats = local_seats(None).unwrap();
    let names: Vec<&str> = seats.iter().map(|seat| seat.name.as_str()).collect();
    assert_eq!(names, ["You", "Camille", "Luc", "Manon"]);
    let kinds: Vec<SeatKind> = seats.iter().map(|seat| seat.kind).collect();
    assert_eq!(
        kinds,
        [SeatKind::Human, SeatKind::Bot, SeatKind::Bot, SeatKind::Bot]
    );
}

#[test]
fn humans_take_the_seats_they_chose_and_bots_the_others() {
    let seats = local_names(&[Some("Ana"), None, Some(" Ben "), Some("")]).unwrap();
    let names: Vec<&str> = seats.iter().map(|seat| seat.name.as_str()).collect();
    assert_eq!(names, ["Ana", "Camille", "Ben", "Luc"]);
    let kinds: Vec<SeatKind> = seats.iter().map(|seat| seat.kind).collect();
    assert_eq!(
        kinds,
        [
            SeatKind::Human,
            SeatKind::Bot,
            SeatKind::Human,
            SeatKind::Bot
        ]
    );
}

#[test]
fn bots_are_not_named_like_a_player() {
    let seats = local_names(&[Some("Camille"), Some("Luc"), None, None]).unwrap();
    let names: Vec<&str> = seats.iter().map(|seat| seat.name.as_str()).collect();
    assert_eq!(names, ["Camille", "Luc", "Manon", "Hugo"]);
}

#[test]
fn needs_two_to_four_players_with_different_short_enough_names() {
    assert_eq!(
        refusal(local_names(&[Some("Ana"), None, None, Some(" ")])),
        "Pass and play needs at least two players."
    );
    assert_eq!(
        refusal(local_names(&[Some("Ana"), Some("ana"), None, None])),
        "Each player needs a different name."
    );
    let long = "B".repeat(31);
    assert_eq!(
        refusal(local_names(&[Some("Ana"), Some(&long), None, None])),
        "Player names are limited to 30 characters."
    );
    assert_eq!(
        refusal(local_names(&[Some("Ana"), Some("Ben")])),
        "Fill in the four seats."
    );
}

#[test]
fn only_the_owner_allows_spectators_and_only_before_the_start() {
    let mut table = private_table();
    assert!(!table.spectators());
    assert!(refusal(table.set_spectators(1, true)).contains("owner"));
    table.set_spectators(0, true).unwrap();
    assert!(table.spectators());
    table.set_spectators(0, false).unwrap();
    assert!(!table.spectators());
}

#[test]
fn public_tables_take_no_spectators() {
    let mut table = public_table();
    assert!(refusal(table.set_spectators(0, true)).contains("Public tables"));
}

#[test]
fn a_player_wears_a_known_avatar_and_takes_it_off() {
    let mut table = private_table();
    assert_eq!(table.seat(0).unwrap().avatar, None);
    table.set_avatar(0, Some("fox")).unwrap();
    assert_eq!(table.seat(0).unwrap().avatar.as_deref(), Some("fox"));
    assert!(matches!(
        table.set_avatar(0, Some("dragon")),
        Err(Refusal::NotFound)
    ));
    assert_eq!(table.seat(0).unwrap().avatar.as_deref(), Some("fox"));
    table.set_avatar(0, None).unwrap();
    assert_eq!(table.seat(0).unwrap().avatar, None);
    assert!(matches!(
        table.set_avatar(2, Some("bee")),
        Err(Refusal::Conflict { .. })
    ));
}

#[test]
fn every_avatar_is_known_once() {
    for avatar in AVATARS {
        assert_eq!(known_avatar(avatar), Some(avatar));
    }
    assert_eq!(known_avatar(""), None);
    let mut sorted = AVATARS.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), AVATARS.len());
}
