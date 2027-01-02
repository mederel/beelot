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
async fn passkey_create(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    options: String,
) -> Result<String, String> {
    let hwnd = window_handle(&window)?;
    tauri::async_runtime::spawn_blocking(move || make(&app, hwnd, options))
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
    let hwnd = window_handle(&window)?;
    tauri::async_runtime::spawn_blocking(move || sign_in(&app, hwnd, options))
        .await
        .map_err(|error| error.to_string())?
}

/// Android: Credential Manager, through the plugin. The window handle is not used there.
#[cfg(target_os = "android")]
fn make(app: &tauri::AppHandle, _hwnd: usize, options: String) -> Result<String, String> {
    tauri_plugin_passkey::create(app, options)
}

#[cfg(target_os = "android")]
fn sign_in(app: &tauri::AppHandle, _hwnd: usize, options: String) -> Result<String, String> {
    tauri_plugin_passkey::get(app, options)
}

/// Windows: the WebAuthn API, over the window. Elsewhere the calls say passkeys are not available.
#[cfg(not(target_os = "android"))]
fn make(_app: &tauri::AppHandle, hwnd: usize, options: String) -> Result<String, String> {
    passkey::native::make_credential(hwnd, &options)
}

#[cfg(not(target_os = "android"))]
fn sign_in(_app: &tauri::AppHandle, hwnd: usize, options: String) -> Result<String, String> {
    passkey::native::get_assertion(hwnd, &options)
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
        .plugin(tauri_plugin_opener::init())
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
            passkey_get,
            sign_in::sign_in_with_browser,
            sign_in::has_session,
            sign_in::sign_out
        ]);
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_window_state::Builder::default().build());
    builder
        .run(tauri::generate_context!())
        .expect("error while running the Beelot app");
}
