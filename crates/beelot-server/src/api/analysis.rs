//! The analysis of a finished round: `GET /api/tables/{id}/analysis`.

use beelot_game::bot::hints::CardReason;
use serde::Serialize;

use super::snapshot::CardView;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CostlyCardView {
    pub trick: usize,
    pub position: usize,
    pub played: CardView,
    pub best: CardView,
    pub points_lost: i32,
    /// Why the better card is better: the hint engine's code, which the client translates (US-243).
    pub reason: CardReason,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisView {
    pub complete: bool,
    pub costly: Vec<CostlyCardView>,
}
