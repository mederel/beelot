//! The snapshot contract: example snapshots, serialized, must match `tests/contract/*.json`. Run with
//! `UPDATE_CONTRACT=1` to rewrite the files after an intended change, and review the diff. Also checks the views and the English messages.

use std::path::PathBuf;
use std::time::Duration;

use beelot_game::bot::strategies;
use beelot_game::{Difficulty, Trump, Variant};
use beelot_server::api::{Viewer, snapshot};
use beelot_server::tables::{Action, Actor, Lobby, Table, TableKind, TableSetup, local_seats};
use serde_json::Value;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

const T0: OffsetDateTime = datetime!(2026-10-24 12:00 UTC);
const TABLE_ID: Uuid = Uuid::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);

fn setup(seed: i64) -> TableSetup {
    TableSetup::seeded(seed).with_strategy(strategies::for_difficulty(Difficulty::Relaxed))
}

fn solo(variant: Variant, seed: i64) -> Table {
    Table::local(
        TABLE_ID,
        Difficulty::Relaxed,
        Lobby::local(local_seats(None).unwrap(), variant, true, true, 1_000),
        setup(seed),
        T0,
    )
}

fn private(variant: Variant, seed: i64) -> Table {
    let lobby = Lobby::private("Ana".into(), None, variant);
    Table::online(
        TABLE_ID,
        TableKind::Private,
        Some("ABC234".into()),
        lobby,
        setup(seed),
        T0,
    )
}

fn act(table: &mut Table, actor: Actor, action: Action) {
    table.apply(actor, action, T0).expect("an accepted action");
}

fn card(table: &Table, seat: usize) -> Action {
    let card = table.board().unwrap().legal_cards(seat)[0];
    Action::Card {
        rank: card.rank.label().into(),
        suit: card.suit,
        declare: Some(true),
    }
}

/// The serialized snapshot, with the random auction id replaced so the files stay stable.
fn json(table: &Table, viewer: Viewer) -> Value {
    let mut value = serde_json::to_value(snapshot(table, viewer, T0)).unwrap();
    if let Some(bidding) = value.get_mut("bidding") {
        bidding["auctionId"] = "<auction-id>".into();
    }
    // The deal order of the hand (US-140) depends on the shuffle, so the golden files leave it out; the test
    // `the_hand_is_also_sent_in_deal_order` covers it.
    for part in ["bidding", "board"] {
        if let Some(object) = value.get_mut(part).and_then(Value::as_object_mut) {
            object.remove("dealt");
        }
    }
    // The undo of a solo table (US-146) has its own tests, so the golden files leave it out.
    if let Some(table) = value.get_mut("table").and_then(Value::as_object_mut) {
        table.remove("undoOffered");
        table.remove("undosLeft");
    }
    value
}

fn check(scenario: &str, value: Value) {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "contract",
        &format!("{scenario}.json"),
    ]
    .iter()
    .collect();
    let text = serde_json::to_string_pretty(&value).unwrap() + "\n";
    if std::env::var_os("UPDATE_CONTRACT").is_some() {
        std::fs::write(&path, text).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("{} is missing: run with UPDATE_CONTRACT=1", path.display()));
    assert_eq!(
        text, expected,
        "the {scenario} snapshot changed: run with UPDATE_CONTRACT=1 and review the diff"
    );
}

#[test]
fn lobby_waiting() {
    let mut table = private(Variant::Classic, 1);
    let ben = table.join("Ben".into(), None, T0).unwrap();
    act(&mut table, Actor::Seat(0), Action::Ready { ready: true });
    let value = json(&table, Viewer::Seat(ben));
    assert_eq!(value["you"], 1);
    assert_eq!(value["table"]["ownerPosition"], 0);
    assert_eq!(value["table"]["seats"][1]["you"], true);
    assert!(value.get("bidding").is_none());
    check("lobby_waiting", value);
}

/// A solo Klaberjass table at the first auction round: two seats, six cards, and the turned-up card (US-219).
#[test]
fn klaberjass_auction() {
    let table = Table::local(
        TABLE_ID,
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(None).unwrap(),
            Variant::Klaberjass,
            false,
            false,
            500,
        ),
        setup(2),
        T0,
    );
    let value = json(&table, Viewer::Device);
    assert_eq!(value["table"]["seats"].as_array().unwrap().len(), 2);
    assert_eq!(value["bidding"]["calls"].as_array().unwrap().len(), 2);
    assert_eq!(value["bidding"]["playerTurn"], true);
    check("klaberjass_auction", value);
}

/// A solo Klaberjass round after the human led and the bot answered: the trick is under review.
#[test]
fn klaberjass_trick() {
    let mut table = Table::local(
        TABLE_ID,
        Difficulty::Relaxed,
        Lobby::local(
            local_seats(None).unwrap(),
            Variant::Klaberjass,
            false,
            false,
            500,
        ),
        setup(2),
        T0,
    );
    let suit = table.bidding().unwrap().upturned_card().unwrap().suit;
    act(&mut table, Actor::Device, Action::Trump { suit });
    let lead = card(&table, 0);
    act(&mut table, Actor::Device, lead);
    let value = json(&table, Viewer::Device);
    assert_eq!(value["board"]["seats"].as_array().unwrap().len(), 2);
    assert_eq!(value["board"]["hand"].as_array().unwrap().len(), 8);
    check("klaberjass_trick", value);
}

/// A solo Schieber Jass table (US-220): nine cards dealt, the human to name a contract or schieben.
#[test]
fn schieber_auction() {
    let table = (0..)
        .map(|seed| solo(Variant::Schieber, seed))
        .find(|table| table.bidding().is_some_and(|b| b.active_seat() == 0))
        .unwrap();
    let value = json(&table, Viewer::Device);
    assert_eq!(value["table"]["variant"], "SCHIEBER");
    assert_eq!(value["table"]["target"], 1_000);
    assert_eq!(value["table"]["obenabeUndenufe"], true);
    assert_eq!(value["bidding"]["hand"].as_array().unwrap().len(), 9);
    assert_eq!(value["bidding"]["schoben"], false);
    assert_eq!(value["bidding"]["obenabeUndenufe"], true);
    assert_eq!(value["bidding"]["playerTurn"], true);
    check("schieber_auction", value);
}

/// After the partner schiebt (US-220), the human is schoben to and must name a contract.
#[test]
fn schieber_schieben() {
    let table = (0..)
        .map(|seed| {
            let table = solo(Variant::Schieber, seed);
            Table::local(
                TABLE_ID,
                Difficulty::Relaxed,
                Lobby::local(
                    local_seats(None).unwrap(),
                    Variant::Schieber,
                    true,
                    true,
                    1_000,
                ),
                setup(seed).with_seeded_first_dealer(seed),
                T0,
            );
            table
        })
        .find(|table| {
            table.bidding().is_some_and(|b| {
                b.completed_board().is_none() && b.active_seat() == 0 && b.auction_view(0).schoben
            })
        })
        .unwrap();
    let value = json(&table, Viewer::Device);
    assert_eq!(value["bidding"]["schoben"], true);
    assert_eq!(value["bidding"]["playerTurn"], true);
    assert_eq!(value["bidding"]["calls"][2]["call"], "Schieben!");
    assert_eq!(value["bidding"]["messageCode"]["code"], "auction-schieben");
    check("schieber_schieben", value);
}

/// A solo Classic table where everyone passed in the first round, so the human may choose another suit.
#[test]
fn classic_auction_round_2() {
    let table = (0..)
        .map(|seed| {
            let mut table = solo(Variant::Classic, seed);
            act(&mut table, Actor::Device, Action::Pass);
            table
        })
        .find(|table| {
            table.board().is_none()
                && table.bidding().unwrap().round() == 2
                && table.bidding().unwrap().active_seat() == 0
        })
        .unwrap();
    let value = json(&table, Viewer::Device);
    let message = value["bidding"]["message"].as_str().unwrap();
    assert!(
        message.starts_with("Everyone passed. Choose any trump suit except "),
        "{message}"
    );
    check("classic_auction_round_2", value);
}

#[test]
fn contree_bidding() {
    let table = (0..)
        .map(|seed| {
            let mut table = solo(Variant::Contree, seed);
            act(
                &mut table,
                Actor::Device,
                Action::Contract {
                    value: 90,
                    suit: Some(Trump::Hearts),
                },
            );
            table
        })
        .find(|table| table.board().is_none() && table.bidding().unwrap().auction().len() > 1)
        .unwrap();
    let value = json(&table, Viewer::Device);
    assert_eq!(value["bidding"]["auction"][0]["call"], "90 Hearts");
    assert_eq!(value["bidding"]["calls"][0]["call"], "90 Hearts");
    check("contree_bidding", value);
}

#[test]
fn trick_under_review() {
    let mut table = private(Variant::Contree, 4);
    act(&mut table, Actor::Seat(0), Action::Ready { ready: true });
    act(
        &mut table,
        Actor::Seat(0),
        Action::Start {
            fill_with_bots: true,
        },
    );
    while table.board().is_none() {
        let action = if table.bidding().unwrap().highest_bid() < 80 {
            Action::Contract {
                value: 80,
                suit: Some(Trump::Spades),
            }
        } else {
            Action::Pass
        };
        act(&mut table, Actor::Seat(0), action);
    }
    while !table.board().unwrap().reviewing_completed_trick() {
        let action = card(&table, 0);
        act(&mut table, Actor::Seat(0), action);
    }
    let value = json(&table, Viewer::Seat(0));
    assert_eq!(value["board"]["reviewingCompletedTrick"], true);
    assert_ne!(value["board"]["trickWinner"], "");
    assert_eq!(value["board"]["currentTrick"].as_array().unwrap().len(), 4);
    check("trick_under_review", value);
}

/// A finished round in which someone's announcements were revealed.
#[test]
fn round_over_with_announcements() {
    let table = (0..)
        .map(|seed| {
            let mut table = solo(Variant::Contree, seed);
            while table.board().is_none() {
                let action = if table.bidding().unwrap().highest_bid() < 80 {
                    Action::Contract {
                        value: 80,
                        suit: Some(Trump::Spades),
                    }
                } else {
                    Action::Pass
                };
                act(&mut table, Actor::Device, action);
            }
            while table.board().unwrap().round_result().is_none() {
                let action = if table.board().unwrap().reviewing_completed_trick() {
                    Action::ContinueTrick
                } else {
                    card(&table, 0)
                };
                act(&mut table, Actor::Device, action);
            }
            table
        })
        .find(|table| {
            !table
                .board()
                .unwrap()
                .round_result()
                .unwrap()
                .announcements
                .is_empty()
        })
        .unwrap();
    let value = json(&table, Viewer::Device);
    let declaration = &value["board"]["roundResult"]["announcements"][0];
    assert!(declaration["player"].is_string());
    assert!(declaration["team"].is_string());
    assert!(declaration["announcements"][0]["topCard"]["symbol"].is_string());
    check("round_over_with_announcements", value);
}

#[test]
fn messages_are_the_expected_english_text() {
    let mut table = private(Variant::Contree, 5);
    for name in ["Ben", "Chloe", "David"] {
        table.join(name.into(), None, T0).unwrap();
    }
    for seat in 0..4 {
        act(&mut table, Actor::Seat(seat), Action::Ready { ready: true });
    }
    act(
        &mut table,
        Actor::Seat(0),
        Action::Start {
            fill_with_bots: false,
        },
    );
    let message = |table: &Table| json(table, Viewer::Seat(0))["bidding"]["message"].clone();
    assert_eq!(
        message(&table),
        "Eight cards have been dealt. Bid from 80 to 160 or pass."
    );
    act(&mut table, Actor::Seat(0), Action::Pass);
    assert_eq!(message(&table), "Ben is deciding.");
    act(
        &mut table,
        Actor::Seat(1),
        Action::Contract {
            value: 90,
            suit: Some(Trump::Hearts),
        },
    );
    assert_eq!(message(&table), "Ben bids 90 Hearts.");
    act(&mut table, Actor::Seat(2), Action::Coinche);
    assert_eq!(message(&table), "Chloe coinches the contract.");
    let calls = json(&table, Viewer::Seat(0))["bidding"]["calls"].clone();
    let calls: Vec<&str> = (0..4)
        .map(|seat| calls[seat]["call"].as_str().unwrap())
        .collect();
    assert_eq!(calls, ["Pass", "90 Hearts", "Coinche!", ""]);

    // Everyone passes: the cards are dealt again.
    let mut redeal = private(Variant::Contree, 6);
    for name in ["Ben", "Chloe", "David"] {
        redeal.join(name.into(), None, T0).unwrap();
    }
    for seat in 0..4 {
        act(
            &mut redeal,
            Actor::Seat(seat),
            Action::Ready { ready: true },
        );
    }
    act(
        &mut redeal,
        Actor::Seat(0),
        Action::Start {
            fill_with_bots: false,
        },
    );
    for seat in 0..4 {
        act(&mut redeal, Actor::Seat(seat), Action::Pass);
    }
    assert_eq!(
        message(&redeal),
        "Everyone passed. The cards have been redealt."
    );
    act(
        &mut redeal,
        Actor::Seat(1),
        Action::Contract {
            value: 80,
            suit: Some(Trump::Clubs),
        },
    );
    for seat in [2, 3, 0] {
        act(&mut redeal, Actor::Seat(seat), Action::Pass);
    }
    assert_eq!(message(&redeal), "The 80 Clubs contract is accepted.");
}

#[test]
fn the_auction_lines_and_calls_are_also_sent_as_codes() {
    let mut table = private(Variant::Contree, 5);
    for name in ["Ben", "Chloe", "David"] {
        table.join(name.into(), None, T0).unwrap();
    }
    for seat in 0..4 {
        act(&mut table, Actor::Seat(seat), Action::Ready { ready: true });
    }
    act(
        &mut table,
        Actor::Seat(0),
        Action::Start {
            fill_with_bots: false,
        },
    );
    let bidding = |table: &Table| json(table, Viewer::Seat(0))["bidding"].clone();
    assert_eq!(
        bidding(&table)["messageCode"],
        serde_json::json!({"code": "auction-dealt-contree", "params": {}})
    );
    act(&mut table, Actor::Seat(0), Action::Pass);
    assert_eq!(
        bidding(&table)["messageCode"],
        serde_json::json!({"code": "auction-deciding", "params": {"name": "Ben"}})
    );
    act(
        &mut table,
        Actor::Seat(1),
        Action::Contract {
            value: 90,
            suit: Some(Trump::Hearts),
        },
    );
    let view = bidding(&table);
    assert_eq!(
        view["messageCode"],
        serde_json::json!({
            "code": "auction-bid",
            "params": {"name": "Ben", "trump": "HEARTS", "value": "90"}
        })
    );
    assert_eq!(
        view["auction"][1]["callCode"],
        serde_json::json!({"code": "call-bid", "params": {"trump": "HEARTS", "value": "90"}})
    );
    assert_eq!(
        view["calls"][0]["callCode"],
        serde_json::json!({"code": "call-pass", "params": {}})
    );
    // A seat that has not called has no call to code.
    assert!(view["calls"][3].get("callCode").is_none());
    assert_eq!(view["calls"][3]["call"], "");
}

#[test]
fn belote_and_rebelote_are_announced() {
    for seed in 0.. {
        let mut table = solo(Variant::Contree, seed);
        while table.board().is_none() {
            let action = if table.bidding().unwrap().highest_bid() < 80 {
                Action::Contract {
                    value: 80,
                    suit: Some(Trump::Spades),
                }
            } else {
                Action::Pass
            };
            act(&mut table, Actor::Device, action);
        }
        let Some(seat) = table
            .board()
            .unwrap()
            .belotes()
            .first()
            .map(|belote| belote.seat)
        else {
            continue;
        };
        let name = table.lobby().seat(seat).unwrap().name.clone();
        let mut messages = Vec::new();
        let mut codes = Vec::new();
        while table.board().unwrap().round_result().is_none() {
            let board = json(&table, Viewer::Device)["board"].clone();
            let message = board["declarationMessage"].clone();
            if messages.last() != Some(&message) {
                messages.push(message);
                codes.push(board["declarationCode"].clone());
            }
            let action = if table.board().unwrap().reviewing_completed_trick() {
                Action::ContinueTrick
            } else {
                card(&table, 0)
            };
            act(&mut table, Actor::Device, action);
        }
        let board = json(&table, Viewer::Device)["board"].clone();
        let last = board["declarationMessage"].clone();
        if messages.last() != Some(&last) {
            messages.push(last);
            codes.push(board["declarationCode"].clone());
        }
        assert!(
            codes[0].is_null(),
            "no code before the first card of the pair"
        );
        for code in [
            serde_json::json!({"code": "declared-belote", "params": {"name": name}}),
            serde_json::json!({"code": "declared-rebelote", "params": {"name": name}}),
        ] {
            assert!(codes.contains(&code), "{codes:?}");
        }
        assert_eq!(
            messages[0], "",
            "nothing is announced before the first card of the pair"
        );
        assert!(
            messages.contains(&Value::from(format!("{name} declares Belote."))),
            "{messages:?}"
        );
        assert!(
            messages.contains(&Value::from(format!(
                "{name} declares Rebelote: 20 bonus points."
            ))),
            "{messages:?}"
        );
        return;
    }
}

// PlayerViewsTest: the views show only what their player can see.

#[test]
fn every_player_sees_which_seat_took_the_contract() {
    let mut table = private(Variant::Contree, 7);
    for name in ["Ben", "Chloe", "David"] {
        table.join(name.into(), None, T0).unwrap();
    }
    for seat in 0..4 {
        act(&mut table, Actor::Seat(seat), Action::Ready { ready: true });
    }
    act(
        &mut table,
        Actor::Seat(0),
        Action::Start {
            fill_with_bots: false,
        },
    );
    act(&mut table, Actor::Seat(0), Action::Pass);
    act(&mut table, Actor::Seat(1), Action::Pass);
    act(&mut table, Actor::Seat(2), Action::Pass);
    act(
        &mut table,
        Actor::Seat(3),
        Action::Contract {
            value: 80,
            suit: Some(Trump::Hearts),
        },
    );
    for seat in 0..3 {
        act(&mut table, Actor::Seat(seat), Action::Pass);
    }
    for seat in 0..4 {
        let value = json(&table, Viewer::Seat(seat));
        assert_eq!(value["board"]["declaringPlayerIndex"], 3);
        assert_eq!(value["board"]["currentPlayerIndex"], seat);
        let hand = value["board"]["hand"].as_array().unwrap();
        assert_eq!(hand.len(), 8, "each player sees their own hand");
        let legal = value["board"]["legalCards"].as_array().unwrap();
        assert_eq!(
            legal.is_empty(),
            seat != 0,
            "only the player to lead has legal cards"
        );
    }
}

#[test]
fn hands_are_shown_only_to_their_player() {
    let mut table = private(Variant::Contree, 8);
    for name in ["Ben", "Chloe", "David"] {
        table.join(name.into(), None, T0).unwrap();
    }
    for seat in 0..4 {
        act(&mut table, Actor::Seat(seat), Action::Ready { ready: true });
    }
    act(
        &mut table,
        Actor::Seat(0),
        Action::Start {
            fill_with_bots: false,
        },
    );
    let hands: Vec<Value> = (0..4)
        .map(|seat| json(&table, Viewer::Seat(seat))["bidding"]["hand"].clone())
        .collect();
    for (seat, hand) in hands.iter().enumerate() {
        let expected = table.bidding().unwrap().hand(seat).len();
        assert_eq!(hand.as_array().unwrap().len(), expected);
        for other in hands.iter().take(seat) {
            assert_ne!(hand, other);
        }
    }
    let text = serde_json::to_string(&snapshot(&table, Viewer::Seat(1), T0)).unwrap();
    for card in table.bidding().unwrap().hand(0) {
        let shown = format!(
            "{{\"rank\":\"{}\",\"suit\":\"{:?}\"",
            card.rank.label(),
            card.suit
        )
        .to_uppercase();
        assert!(
            !text.to_uppercase().contains(&shown),
            "Ben does not see Ana's {card}"
        );
    }
}

#[test]
fn bot_fill_deadline_is_shown_while_a_public_table_waits() {
    let lobby = Lobby::public(
        "Ana".into(),
        None,
        Variant::Classic,
        T0 + Duration::from_secs(60),
    );
    let mut table = Table::online(TABLE_ID, TableKind::Public, None, lobby, setup(9), T0);
    let value = json(&table, Viewer::Seat(0));
    assert_eq!(value["table"]["botFillAt"], "2026-10-24T12:01:00Z");
    assert_eq!(value["table"]["publicTable"], true);
    assert!(table.fill_with_bots_if_due(T0 + Duration::from_secs(60)));
    assert!(json(&table, Viewer::Seat(0))["table"]["botFillAt"].is_null());
}

#[test]
fn the_hand_is_also_sent_in_deal_order() {
    let table = solo(Variant::Classic, 11);
    let bidding = table.bidding().unwrap();
    let value = serde_json::to_value(snapshot(&table, Viewer::Seat(0), T0)).unwrap();
    let dealt = value["bidding"]["dealt"].as_array().unwrap();
    let hand = value["bidding"]["hand"].as_array().unwrap();
    assert_eq!(dealt.len(), hand.len());
    // The cards are the viewer's own, in the order the deal gave them, and the same set as the sorted hand.
    let labels: Vec<String> = bidding
        .hand(0)
        .iter()
        .map(|card| card.rank.label().to_uppercase())
        .collect();
    let sent: Vec<String> = dealt
        .iter()
        .map(|card| card["rank"].as_str().unwrap().to_uppercase())
        .collect();
    assert_eq!(sent, labels);
    for card in dealt {
        assert!(hand.contains(card), "{card} is in the hand");
    }
}

/// The moves of a table (US-163) are the calls and the cards, the bots' included: the seat's own disconnection and return, which
/// raise the version, do not count, so a player who was away while nobody played is told nothing was missed.
#[test]
fn moves_count_calls_and_cards_but_not_presence() {
    let mut solo_table = solo(Variant::Classic, 3);
    let before = solo_table.moves();
    act(&mut solo_table, Actor::Device, Action::Pass);
    assert!(solo_table.moves() > before, "a call is a move");
    assert_eq!(
        json(&solo_table, Viewer::Device)["moves"],
        solo_table.moves()
    );

    let mut table = private(Variant::Contree, 4);
    act(&mut table, Actor::Seat(0), Action::Ready { ready: true });
    act(
        &mut table,
        Actor::Seat(0),
        Action::Start {
            fill_with_bots: true,
        },
    );
    let (moves, version) = (table.moves(), table.version());
    table.disconnect(0, T0).unwrap();
    table.reconnect(0).unwrap();
    assert!(table.version() > version, "presence raises the version");
    assert_eq!(table.moves(), moves, "presence is not a move");
    act(
        &mut table,
        Actor::Seat(0),
        Action::React {
            reaction: beelot_server::tables::reactions::TableReaction::Wow,
        },
    );
    assert_eq!(table.moves(), moves, "a reaction is not a move");
}
