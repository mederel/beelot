//! The Beelot app: the built Svelte screens (`crates/beelot-server/static`) in the system web view. The window opens
//! maximised and keeps its size and place between launches (the window-state plugin). The table calls of a solo game are
//! answered on the device (`local`, from `beelot-device`); the screens that need the server are not answered offline.
//! Passkeys on Windows go through the WebAuthn API (`passkey.rs`, US-312). On Android the same screens run in the web view
//! (`#[tauri::mobile_entry_point]`).

use tauri::Manager;

mod local;
pub mod passkey;
mod sign_in;

/// Makes a passkey for the sign-up options the server sent; answers the JSON the server reads.
#[tauri::command]
async fn passkey_create(window: tauri::WebviewWindow, options: String) -> Result<String, String> {
    let hwnd = window_handle(&window)?;
    tauri::async_runtime::spawn_blocking(move || passkey::native::make_credential(hwnd, &options))
        .await
        .map_err(|error| error.to_string())?
}

/// Signs in with a passkey for the sign-in options the server sent; answers the JSON the server reads.
#[tauri::command]
async fn passkey_get(window: tauri::WebviewWindow, options: String) -> Result<String, String> {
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

/// Shares a game file through Android's share sheet: `data` is the file's bytes in base64. Elsewhere the page saves it.
#[tauri::command]
fn share_file(app: tauri::AppHandle, name: String, data: String) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        tauri_plugin_share_file::share(&app, name, data)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, name, data);
        Err("sharing is only for the Android app".to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_share_file::init())
        .setup(|app| {
            // The saved solo games live in the app's private data folder: uninstalling the app removes them.
            let folder = app.path().app_data_dir()?.join("games");
            app.manage(local::Device::open(folder));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            local::table_request,
            passkey_create,
            passkey_get,
            sign_in::sign_in_with_browser,
            sign_in::has_session,
            sign_in::sign_out,
            share_file
        ]);
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_window_state::Builder::default().build());
    builder
        .run(tauri::generate_context!())
        .expect("error while running the Beelot app");
}
