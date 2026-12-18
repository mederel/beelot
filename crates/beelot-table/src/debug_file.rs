//! The file a player downloads to debug a game offline (US-262): the table's origin and its events, which are enough to
//! rebuild it with [`Table::replay`], and a summary of the deals to read without replaying. The accounts and the names
//! of the other humans are left out.

use std::collections::HashMap;

use beelot_game::match_score::MatchScore;
use beelot_game::{Difficulty, Variant};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::event::{Entry, Event, Origin};
use crate::seats::{SeatKind, TableKind};
use crate::table::{Table, TableSetup};

/// The format of the file; it changes only when `Origin` or `Event` change incompatibly.
pub const FORMAT: &str = "beelot-debug-1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugFile {
    pub format: String,
    #[serde(with = "time::serde::rfc3339")]
    pub exported_at: OffsetDateTime,
    pub server: ServerInfo,
    pub table: TableInfo,
    pub seats: Vec<SeatInfo>,
    pub origin: Origin,
    pub entries: Vec<Entry>,
    pub summary: Summary,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerInfo {
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableInfo {
    pub id: Uuid,
    pub kind: TableKind,
    pub variant: Variant,
    pub difficulty: Option<Difficulty>,
    pub finished: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeatInfo {
    pub seat: usize,
    pub name: String,
    pub bot: bool,
    /// The seat of the player who downloaded the file.
    pub you: bool,
}

/// What the events say, in a readable form; a replay ignores it and compares with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub deals: Vec<Deal>,
    /// The score of the match as the table holds it.
    pub scores: Option<MatchScore>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Deal {
    pub dealer: usize,
    pub seed: i64,
    pub from_pile: bool,
    pub bids: Vec<Bid>,
    pub tricks: Vec<Vec<Played>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bid {
    pub seat: usize,
    pub decision: Value,
    pub by_bot: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Played {
    pub seat: usize,
    pub card: String,
    pub declare: bool,
    pub by_bot: bool,
}

impl DebugFile {
    /// The file of `table` for the player in seat `you` (none for the one device of a local table, which keeps every
    /// name), made at `exported_at` by a server of `server_version`.
    pub fn of(
        table: &Table,
        you: Option<usize>,
        exported_at: OffsetDateTime,
        server_version: &str,
    ) -> Self {
        let lobby = table.lobby();
        let redact = table.origin().kind != TableKind::Local;
        let own_name = you
            .and_then(|seat| lobby.seat(seat))
            .map(|seat| seat.name.clone());
        let bots: Vec<String> = (0..4)
            .filter_map(|position| lobby.seat(position))
            .filter(|seat| seat.kind == SeatKind::Bot)
            .map(|seat| seat.name.clone())
            .collect();
        let mut names = Names {
            keep: own_name,
            bots,
            others: HashMap::new(),
            redact,
        };
        let seats = (0..4)
            .filter_map(|position| {
                lobby.seat(position).map(|seat| SeatInfo {
                    seat: position,
                    name: names.shown(&seat.name),
                    bot: seat.kind == SeatKind::Bot,
                    you: you == Some(position),
                })
            })
            .collect();
        let mut origin = serde_json::to_value(table.origin()).unwrap_or(Value::Null);
        let mut entries = serde_json::to_value(table.entries()).unwrap_or(Value::Null);
        scrub(&mut origin, &mut names);
        scrub(&mut entries, &mut names);
        Self {
            format: FORMAT.to_owned(),
            exported_at,
            server: ServerInfo {
                version: server_version.to_owned(),
            },
            table: TableInfo {
                id: table.origin().id,
                kind: table.origin().kind,
                variant: lobby.variant(),
                difficulty: table.origin().difficulty,
                finished: table.match_score().is_some_and(MatchScore::complete),
                version: table.version(),
            },
            seats,
            // A value this very table serialised: it reads back.
            origin: serde_json::from_value(origin).expect("the origin reads back"),
            entries: serde_json::from_value(entries).expect("the entries read back"),
            summary: Summary {
                deals: deals(table.entries()),
                scores: table.match_score().cloned(),
            },
        }
    }

    /// Rebuilds the table from the file's origin and entries.
    pub fn replay(&self) -> Result<Table, String> {
        if self.format != FORMAT {
            return Err(format!("the format `{}` is not `{FORMAT}`", self.format));
        }
        Table::replay(&self.origin, TableSetup::default(), &self.entries)
            .map_err(|refusal| format!("the events were refused at replay: {refusal:?}"))
    }

    /// Replays the file and checks that the deals and the score come out as the summary says.
    pub fn check(&self) -> Result<Table, String> {
        let table = self.replay()?;
        let deals = deals(&self.entries);
        if deals != self.summary.deals {
            return Err("the deals of the summary differ from those of the events".to_owned());
        }
        if table.match_score() != self.summary.scores.as_ref() {
            return Err("the score of the replay differs from the summary's".to_owned());
        }
        Ok(table)
    }
}

/// What to show of a name: the downloader's and the bots' as they are, the other humans' as `Player 2`, `Player 3`…
struct Names {
    keep: Option<String>,
    bots: Vec<String>,
    others: HashMap<String, String>,
    redact: bool,
}

impl Names {
    fn shown(&mut self, name: &str) -> String {
        if !self.redact
            || self.keep.as_deref() == Some(name)
            || self.bots.iter().any(|bot| bot == name)
        {
            return name.to_owned();
        }
        let next = self.others.len() + 2;
        self.others
            .entry(name.to_owned())
            .or_insert_with(|| format!("Player {next}"))
            .clone()
    }
}

/// Takes the accounts and the invitation code out of `value`, and the names of the other humans.
fn scrub(value: &mut Value, names: &mut Names) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map.iter_mut() {
                match (key.as_str(), &*inner) {
                    // A nil id keeps the type of the field: `Option<Uuid>` and `Uuid` both read it.
                    ("account", Value::String(_)) => {
                        *inner = Value::String(Uuid::nil().to_string());
                    }
                    ("invitation_code", Value::String(_)) => *inner = Value::Null,
                    ("name", Value::String(name)) => {
                        let shown = names.shown(&name.clone());
                        *inner = Value::String(shown);
                    }
                    _ => scrub(inner, names),
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                scrub(item, names);
            }
        }
        _ => {}
    }
}

/// The deals the events tell, bid by bid and card by card.
pub fn deals(entries: &[Entry]) -> Vec<Deal> {
    let mut deals: Vec<Deal> = Vec::new();
    let mut trick: Vec<Played> = Vec::new();
    for entry in entries {
        match &entry.event {
            Event::Dealt {
                dealer,
                seed,
                from_pile,
            } => {
                close(&mut deals, &mut trick);
                deals.push(Deal {
                    dealer: *dealer,
                    seed: *seed,
                    from_pile: *from_pile,
                    bids: Vec::new(),
                    tricks: Vec::new(),
                });
            }
            Event::Called {
                seat,
                decision,
                by_bot,
                ..
            } => {
                if let Some(deal) = deals.last_mut() {
                    deal.bids.push(Bid {
                        seat: *seat,
                        decision: serde_json::to_value(decision).unwrap_or(Value::Null),
                        by_bot: *by_bot,
                    });
                }
            }
            Event::CardPlayed {
                seat,
                card,
                declare,
                by_bot,
                ..
            } => trick.push(Played {
                seat: *seat,
                card: card.to_string(),
                declare: *declare,
                by_bot: *by_bot,
            }),
            Event::CardTakenBack => {
                trick.pop();
            }
            Event::TrickCollected => {
                if let Some(deal) = deals.last_mut() {
                    deal.tricks.push(std::mem::take(&mut trick));
                }
            }
            // The last trick, played by the board once the one before it was collected (the trick buffer is empty).
            Event::LastTrickPlayed { plays } => {
                if let Some(deal) = deals.last_mut() {
                    deal.tricks.push(
                        plays
                            .iter()
                            .map(|&(seat, card)| Played {
                                seat,
                                card: card.to_string(),
                                declare: false,
                                by_bot: true,
                            })
                            .collect(),
                    );
                }
            }
            _ => {}
        }
    }
    close(&mut deals, &mut trick);
    deals
}

/// A trick not yet collected when the deal ends (or the log): it stays at the end of the deal.
fn close(deals: &mut [Deal], trick: &mut Vec<Played>) {
    if trick.is_empty() {
        return;
    }
    if let Some(deal) = deals.last_mut() {
        deal.tricks.push(std::mem::take(trick));
    }
    trick.clear();
}
