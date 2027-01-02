//! The desktop shell: the built Svelte screens (`crates/beelot-server/static`) in the system web view. The window opens
//! maximised and keeps its size and place between launches (the window-state plugin). Screens that need the server are
//! not answered offline yet: the local table transport is US-303's second part.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .run(tauri::generate_context!())
        .expect("error while running the Beelot shell");
}
