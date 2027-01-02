//! The desktop shell: the built Svelte screens (`crates/beelot-server/static`) in the system web view. The window opens
//! maximised and keeps its size and place between launches (the window-state plugin). The table calls of a solo game are
//! answered on the device (`local`, from `beelot-device`); the screens that need the server are not answered offline.

use std::sync::Mutex;

mod local;
mod sign_in;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_opener::init())
        .manage(local::Device(Mutex::new(beelot_device::Store::new())))
        .invoke_handler(tauri::generate_handler![
            local::table_request,
            sign_in::sign_in_with_browser,
            sign_in::has_session,
            sign_in::sign_out
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Beelot shell");
}
