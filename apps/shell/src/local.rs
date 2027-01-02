//! The table calls the web client makes, answered on the device (US-303): one command carries the client's method, path
//! and JSON body to `beelot_device::Store`, which answers with the JSON the server would send.

use std::sync::Mutex;

use beelot_device::{Failure, Store};
use serde_json::Value;
use tauri::State;

/// The device's local tables, for the whole run of the app.
pub struct Device(pub Mutex<Store>);

#[tauri::command]
pub fn table_request(
    device: State<'_, Device>,
    method: String,
    path: String,
    body: Option<String>,
) -> Result<Value, Failure> {
    let mut store = device.0.lock().map_err(|_| Failure {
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
    store.request(&method, &path, body, time::OffsetDateTime::now_utc())
}
