//! The Beelot app: the built Svelte screens (`crates/beelot-server/static`) in the system web view. On the desktop the
//! window opens maximised and keeps its size and place between launches (the window-state plugin). On Android the same
//! screens run in the web view (`#[tauri::mobile_entry_point]`). Screens that need the server are not answered offline
//! yet: the local table transport is US-303's second part.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_window_state::Builder::default().build());
    builder
        .run(tauri::generate_context!())
        .expect("error while running the Beelot app");
}
