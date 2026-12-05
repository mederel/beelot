//! What a table tells whoever runs it, without knowing who: the server counts matches in its metrics.

use super::TableKind;

pub trait Observer: Send + Sync {
    /// A match began at a table of `kind`.
    fn match_started(&self, kind: TableKind);
    /// A match reached its target at a table of `kind`.
    fn match_completed(&self, kind: TableKind);
    /// A player's seat came back from a disconnection after `away` (US-233).
    fn seat_reconnected(&self, _kind: TableKind, _away: std::time::Duration) {}
    /// A bot took the seat of a player who stayed away past the reconnection delay (US-233).
    fn seat_taken_over(&self, _kind: TableKind) {}
    /// A player took their seat back from the bot that played it (US-233).
    fn seat_taken_back(&self, _kind: TableKind) {}
    /// Every human seat of a match in play went to a bot: the match was abandoned after a disconnection (US-233).
    fn match_abandoned(&self, _kind: TableKind) {}
}

/// Tells nobody.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoObserver;

impl Observer for NoObserver {
    fn match_started(&self, _: TableKind) {}
    fn match_completed(&self, _: TableKind) {}
}
