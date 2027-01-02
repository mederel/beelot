//! The table calls the web client makes, answered on the device (US-303): one command carries the client's method, path
//! and JSON body to `beelot_device::Store`, which answers with the JSON the server would send. Each table is kept in the
//! app's private data folder after every accepted change, and brought back when the app opens (US-306).

use std::path::PathBuf;
use std::sync::Mutex;

use beelot_device::{Failure, SavedGame, Store};
use serde_json::Value;
use tauri::State;
use uuid::Uuid;

/// The device's local tables, and the folder where each one is saved as `<id>.json`.
pub struct Device {
    store: Mutex<Store>,
    folder: PathBuf,
}

impl Device {
    /// Opens the device's tables from `folder`. A saved game that no longer resumes is removed, not shown.
    pub fn open(folder: PathBuf) -> Self {
        let mut store = Store::new();
        if let Ok(entries) = std::fs::read_dir(&folder) {
            for entry in entries.flatten() {
                let path = entry.path();
                let saved = std::fs::read_to_string(&path)
                    .ok()
                    .and_then(|text| serde_json::from_str::<SavedGame>(&text).ok());
                if !saved.is_some_and(|saved| store.resume(&saved).is_ok()) {
                    let _ = std::fs::remove_file(&path);
                }
            }
        }
        Self {
            store: Mutex::new(store),
            folder,
        }
    }

    fn save(&self, store: &Store, id: Uuid) {
        let Some(saved) = store.saved(id) else { return };
        let _ = std::fs::create_dir_all(&self.folder);
        if let Ok(text) = serde_json::to_string(&saved) {
            let _ = std::fs::write(self.folder.join(format!("{id}.json")), text);
        }
    }
}

#[tauri::command]
pub fn table_request(
    device: State<'_, Device>,
    method: String,
    path: String,
    body: Option<String>,
) -> Result<Value, Failure> {
    let mut store = device.store.lock().map_err(|_| Failure {
        status: 500,
        code: "internal".to_string(),
        message: "the device's tables are unavailable".to_string(),
    })?;
    // The client sends its JSON body as text: it is read here, where the device's rules are.
    let body = body
        .map(|text| serde_json::from_str::<Value>(&text))
        .transpose()
        .map_err(|_| Failure {
            status: 400,
            code: "bad-request".to_string(),
            message: "the request body is not JSON".to_string(),
        })?;
    let answer = store.request(&method, &path, body, time::OffsetDateTime::now_utc())?;
    // A table that changed is saved: a new table, or an accepted action.
    if method == "POST" && path.starts_with("/api/tables") {
        if let Some(id) = answer["tableId"]
            .as_str()
            .and_then(|id| Uuid::parse_str(id).ok())
        {
            device.save(&store, id);
        }
    }
    Ok(answer)
}
