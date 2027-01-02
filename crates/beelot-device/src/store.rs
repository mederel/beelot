//! The device's local tables behind the web client's table calls (US-303): a JSON request in, a JSON answer out, the
//! same shapes as the server's `/api/tables` routes. The app's shell passes the client's requests here; nothing here
//! does I/O, and the server is never asked.

use std::collections::HashMap;

use beelot_game::{Difficulty, Variant};
use beelot_table::{Action, Refusal};
use serde::Serialize;
use serde_json::{Value, json};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{LocalGame, LocalSetup, ResumeError, SavedGame};

/// A request the device does not answer: an HTTP-like status, a code and the English message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub status: u16,
    pub code: String,
    pub message: String,
}

impl Failure {
    fn new(status: u16, code: &str, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.to_string(),
            message: message.into(),
        }
    }
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::NotFound => Failure::new(404, "not-found", "not found"),
            Refusal::NotSeated => Failure::new(403, "not-seated", "not seated at this table"),
            Refusal::Conflict { code, message } => Failure::new(409, code, message.english()),
            Refusal::Internal(message) => Failure::new(500, "internal", message),
        }
    }
}

/// The local tables of the device, by id.
#[derive(Default)]
pub struct Store {
    games: HashMap<Uuid, LocalGame>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    /// Answers one request. `method` and `path` are the web client's (`GET /api/tables/{id}`, `POST /api/tables`...),
    /// `body` its JSON. Routes the device does not answer fail with `offline-only`: the screens show it as offline.
    pub fn request(
        &mut self,
        method: &str,
        path: &str,
        body: Option<Value>,
        now: OffsetDateTime,
    ) -> Result<Value, Failure> {
        let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
        match (method, segments.as_slice()) {
            ("POST", ["api", "tables"]) => self.create(body, now),
            ("GET", ["api", "tables", id]) => {
                let game = self.game(id)?;
                to_json(game.snapshot(now))
            }
            ("POST", ["api", "tables", id, "actions"]) => {
                let action: Action =
                    serde_json::from_value(body.unwrap_or(Value::Null)).map_err(|_| {
                        Failure::new(400, "bad-request", "the action is not one the rules know")
                    })?;
                let game = self.game_mut(id)?;
                let snapshot = game.act(action, now)?;
                to_json(snapshot)
            }
            ("GET", ["api", "tables", id, "hint"]) => {
                let game = self.game(id)?;
                to_json(game.hint()?)
            }
            _ => Err(Failure::new(404, "offline-only", "this needs the server")),
        }
    }

    fn create(&mut self, body: Option<Value>, now: OffsetDateTime) -> Result<Value, Failure> {
        let body = body.unwrap_or_else(|| json!({}));
        if body.get("kind").and_then(Value::as_str) != Some("LOCAL") {
            return Err(Failure::new(
                403,
                "offline-only",
                "only a solo table is played without the server",
            ));
        }
        let variant = match body.get("variant") {
            None | Some(Value::Null) => Variant::Classic,
            Some(value) => serde_json::from_value(value.clone())
                .map_err(|_| Failure::new(400, "bad-request", "unknown variant"))?,
        };
        let difficulty = match body.get("difficulty") {
            None | Some(Value::Null) => Difficulty::Relaxed,
            Some(value) => serde_json::from_value(value.clone())
                .map_err(|_| Failure::new(400, "bad-request", "unknown difficulty"))?,
        };
        let id = Uuid::new_v4();
        let seed = i64::from_le_bytes(id.as_bytes()[..8].try_into().expect("eight bytes"));
        let setup = LocalSetup {
            id,
            seed,
            difficulty,
            variant,
            announcements: body
                .get("announcements")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            all_trumps: body
                .get("allTrumps")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            target: body
                .get("target")
                .and_then(Value::as_i64)
                .map(|target| target as i32)
                .unwrap_or(1000),
        };
        let game = LocalGame::start(setup, now)?;
        self.games.insert(id, game);
        Ok(json!({ "tableId": id.to_string(), "playerToken": "device" }))
    }

    /// The game as it is now, for the device's private storage: None when the table is not on this device.
    pub fn saved(&self, id: Uuid) -> Option<SavedGame> {
        self.games.get(&id).map(LocalGame::save)
    }

    /// Brings back a saved game at start (US-306): its actions are replayed, and it answers the table calls again.
    pub fn resume(&mut self, saved: &SavedGame) -> Result<Uuid, ResumeError> {
        let game = LocalGame::resume(saved)?;
        let id = game.id();
        self.games.insert(id, game);
        Ok(id)
    }

    /// Forgets a table: its saved game is removed from the device's storage by the app.
    pub fn forget(&mut self, id: Uuid) {
        self.games.remove(&id);
    }

    fn game(&self, id: &str) -> Result<&LocalGame, Failure> {
        let id = parse_id(id)?;
        self.games
            .get(&id)
            .ok_or_else(|| Failure::new(404, "not-found", "no such table on this device"))
    }

    fn game_mut(&mut self, id: &str) -> Result<&mut LocalGame, Failure> {
        let id = parse_id(id)?;
        self.games
            .get_mut(&id)
            .ok_or_else(|| Failure::new(404, "not-found", "no such table on this device"))
    }
}

fn parse_id(id: &str) -> Result<Uuid, Failure> {
    Uuid::parse_str(id).map_err(|_| Failure::new(404, "not-found", "no such table on this device"))
}

fn to_json(value: impl Serialize) -> Result<Value, Failure> {
    serde_json::to_value(value).map_err(|error| Failure::new(500, "internal", error.to_string()))
}
