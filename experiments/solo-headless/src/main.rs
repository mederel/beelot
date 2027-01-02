//! Throwaway: one solo game with the engine on this machine and no server.
//! Seat 0 is the human: in the auction it passes or bids 80 hearts, and it plays its first legal card.
//! Its three bots answer inside the table. Stops after BUDGET actions or when the match is over.
use beelot_game::{Difficulty, Trump, Variant};
use beelot_table::seats::{Lobby, local_seats};
use beelot_table::{Action, Actor, Table, TableSetup};
use time::macros::datetime;
use uuid::Uuid;

const BUDGET: usize = 2000;

fn main() {
    let now = datetime!(2027-01-02 12:00 UTC);
    let lobby = Lobby::local(local_seats(None).unwrap(), Variant::Classic, false, false, 1000);
    let mut table = Table::local(Uuid::new_v4(), Difficulty::Relaxed, lobby, TableSetup::seeded(5), now);

    let (mut accepted, mut refused, mut stuck) = (0usize, 0usize, 0usize);
    let mut shown_refusals = 0;
    for _ in 0..BUDGET {
        let mut candidates: Vec<Action> = Vec::new();
        if let Some(board) = table.board() {
            for card in board.legal_cards(0) {
                let rank = card.rank.label().to_string();
                candidates.push(Action::Card { rank, suit: card.suit, declare: None });
            }
        }
        if table.bidding().is_some() {
            candidates.push(Action::Pass);
            candidates.push(Action::Contract { value: 80, suit: Some(Trump::Hearts) });
        }
        candidates.extend([Action::ContinueTrick, Action::NextRound, Action::Ready { ready: true }, Action::Start { fill_with_bots: true }]);

        let mut moved = false;
        for action in candidates {
            let label = format!("{action:?}");
            let before = table.entries().len();
            match table.apply(Actor::Device, action, now) {
                Ok(_) if table.entries().len() > before => { accepted += 1; moved = true; break; }
                Ok(_) => {}
                Err(e) => {
                    refused += 1;
                    if shown_refusals < 3 { shown_refusals += 1; println!("refused {label}: {e:?}"); }
                }
            }
        }
        if !moved && stuck >= 19 { for a in [Action::ContinueTrick, Action::NextRound] { let label = format!("{a:?}"); println!("stall try {label}: {:?}", table.apply(Actor::Device, a, now).err().map(|e| format!("{e:?}").chars().take(160).collect::<String>())); } println!("stall active={:?}", table.board().map(|b| b.active_seat())); }
        if moved { stuck = 0 } else { stuck += 1; if stuck > 20 { break; } }
        if table.entries().iter().any(|e| format!("{:?}", e.event).contains("MatchEnded")) { break; }
    }
    if let Some(b) = table.board() { println!("board active_seat={} legal0={}", b.active_seat(), b.legal_cards(0).len()); }
    println!("accepted={accepted} refused={refused} stuck={stuck} log_entries={}", table.entries().len());
    for e in table.entries().iter().rev().take(4) { println!("  {:?}", e.event); }
}
