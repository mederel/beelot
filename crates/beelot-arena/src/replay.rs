//! Replays the debug file of a game offline (US-262): rebuilds the table from the file's origin and events, and tells the
//! game deal by deal.

use std::fmt::Write;

use beelot_table::DebugFile;
use beelot_table::debug_file::{FORMAT, deals};

/// Reads the text of a debug file; a file of another format is refused before anything else.
pub fn read(text: &str) -> Result<DebugFile, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("not a JSON file: {error}"))?;
    match value["format"].as_str() {
        Some(FORMAT) => {}
        Some(other) => return Err(format!("the format `{other}` is not `{FORMAT}`")),
        None => return Err("not a Beelot debug file: it has no `format`".to_owned()),
    }
    serde_json::from_value(value).map_err(|error| format!("not a readable debug file: {error}"))
}

/// The game as the file tells it, replayed up to `until` (a version of the table; the whole game when none). With
/// `check`, the whole file must also replay to the deals and the score its summary gives.
pub fn report(file: &DebugFile, until: Option<u64>, check: bool) -> Result<String, String> {
    let kept: Vec<_> = file
        .entries
        .iter()
        .filter(|entry| until.is_none_or(|version| entry.version <= version))
        .cloned()
        .collect();
    let mut cut = file.clone();
    cut.entries = kept;
    let table = if check && until.is_none() {
        file.check()?
    } else {
        cut.replay()?
    };

    let mut out = String::new();
    let info = &file.table;
    let _ = writeln!(
        out,
        "Table {} ({:?}, {:?}), file of {} by server {}",
        info.id, info.variant, info.kind, file.exported_at, file.server.version
    );
    for seat in &file.seats {
        let _ = writeln!(
            out,
            "  seat {}: {}{}{}",
            seat.seat,
            seat.name,
            if seat.bot { " (bot)" } else { "" },
            if seat.you { " (the downloader)" } else { "" }
        );
    }
    for (number, deal) in deals(&cut.entries).iter().enumerate() {
        let _ = writeln!(
            out,
            "Deal {}: dealer {}, seed {}{}",
            number + 1,
            deal.dealer,
            deal.seed,
            if deal.from_pile {
                ", from the pile"
            } else {
                ""
            }
        );
        for bid in &deal.bids {
            let _ = writeln!(
                out,
                "  seat {} calls {}{}",
                bid.seat,
                bid.decision,
                if bid.by_bot { " (bot)" } else { "" }
            );
        }
        for (trick, played) in deal.tricks.iter().enumerate() {
            let cards: Vec<String> = played
                .iter()
                .map(|card| format!("{}:{}", card.seat, card.card))
                .collect();
            let _ = writeln!(out, "  trick {}: {}", trick + 1, cards.join(" "));
        }
    }
    match table.match_score() {
        Some(score) => {
            let _ = writeln!(
                out,
                "Score: North–South {}, East–West {}, target {}{}",
                score.north_south(),
                score.east_west(),
                score.target(),
                if score.complete() { " (finished)" } else { "" }
            );
        }
        None => {
            let _ = writeln!(out, "No match has begun.");
        }
    }
    if check {
        let _ = writeln!(out, "Check: the file replays to its summary.");
    }
    Ok(out)
}
