//! The Beelot app: the built Svelte screens (`crates/beelot-server/static`) in the system web view. The window opens
//! maximised and keeps its size and place between launches (the window-state plugin). The table calls of a solo game are
//! answered on the device (`local`, from `beelot-device`); the screens that need the server are not answered offline.
//! Passkeys on Windows go through the WebAuthn API (`passkey.rs`, US-312). On Android the same screens run in the web view
//! (`#[tauri::mobile_entry_point]`).

use tauri::Manager;

mod local;
pub mod passkey;

/// Makes a passkey for the sign-up options the server sent; answers the JSON the server reads.
#[tauri::command]
async fn passkey_create(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    options: String,
) -> Result<String, String> {
    #[cfg(target_os = "android")]
    {
        let _ = &window;
        return tauri::async_runtime::spawn_blocking(move || tauri_plugin_passkey::create(&app, options))
            .await
            .map_err(|error| error.to_string())?;
    }
    #[cfg(not(target_os = "android"))]
    let _ = &app;
    #[cfg(not(target_os = "android"))]
    let hwnd = window_handle(&window)?;
    tauri::async_runtime::spawn_blocking(move || passkey::native::make_credential(hwnd, &options))
        .await
        .map_err(|error| error.to_string())?
}

/// Signs in with a passkey for the sign-in options the server sent; answers the JSON the server reads.
#[tauri::command]
async fn passkey_get(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    options: String,
) -> Result<String, String> {
    #[cfg(target_os = "android")]
    {
        let _ = &window;
        return tauri::async_runtime::spawn_blocking(move || tauri_plugin_passkey::get(&app, options))
            .await
            .map_err(|error| error.to_string())?;
    }
    #[cfg(not(target_os = "android"))]
    let _ = &app;
    #[cfg(not(target_os = "android"))]
    let hwnd = window_handle(&window)?;
    tauri::async_runtime::spawn_blocking(move || passkey::native::get_assertion(hwnd, &options))
        .await
        .map_err(|error| error.to_string())?
}

/// The window's handle, which the WebAuthn prompt is shown over. Off Windows there is none.
#[cfg(windows)]
fn window_handle(window: &tauri::WebviewWindow) -> Result<usize, String> {
    window
        .hwnd()
        .map(|handle| handle.0 as usize)
        .map_err(|error| error.to_string())
}

#[cfg(not(windows))]
fn window_handle(_window: &tauri::WebviewWindow) -> Result<usize, String> {
    Ok(0)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .setup(|app| {
            // The saved solo games live in the app's private data folder: uninstalling the app removes them.
            let folder = app.path().app_data_dir()?.join("games");
            app.manage(local::Device::open(folder));
            Ok(())
        })
        .plugin(tauri_plugin_passkey::init())
        .invoke_handler(tauri::generate_handler![
            local::table_request,
            passkey_create,
            passkey_get
        ]);
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_window_state::Builder::default().build());
    builder
        .run(tauri::generate_context!())
        .expect("error while running the Beelot app");
}
