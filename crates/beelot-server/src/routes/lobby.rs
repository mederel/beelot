//! `GET /api/lobby/activity`: how many players wait at the public tables, how many public tables are in play (US-229)
//! and how many humans are connected to a table (US-247). The counts come from the registry, are the same for everyone,
//! and are kept for a few seconds.

use std::convert::Infallible;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

use crate::app::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/api/lobby/activity", get(activity))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Activity {
    waiting: usize,
    tables: usize,
    /// The humans connected to a table, whatever its kind (US-247).
    online: usize,
}

async fn activity(State(state): State<AppState>) -> Json<Activity> {
    let counts = state
        .lobby_activity
        .get("lobby", {
            let registry = state.registry.clone();
            move || {
                let registry = registry.clone();
                async move { Ok::<_, Infallible>(registry.lobby_activity()) }
            }
        })
        .await
        .unwrap_or_else(|never| match never {});
    Json(Activity {
        waiting: counts.waiting,
        tables: counts.tables,
        online: counts.online,
    })
}
