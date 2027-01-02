//! The desktop shell: the built Svelte screens (`crates/beelot-server/static`) in the system web view. The window opens
//! maximised and keeps its size and place between launches (the window-state plugin). The table calls of a solo game are
//! answered on the device (`local`, from `beelot-device`); the screens that need the server are not answered offline.

use tauri::Manager;

mod local;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            // The saved solo games live in the app's private data folder: uninstalling the app removes them.
            let folder = app.path().app_data_dir()?.join("games");
            app.manage(local::Device::open(folder));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![local::table_request])
        .run(tauri::generate_context!())
        .expect("error while running the Beelot shell");
}
