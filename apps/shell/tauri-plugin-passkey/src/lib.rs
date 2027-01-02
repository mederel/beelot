//! Passkeys on Android (US-310, ADR-013): the app asks Credential Manager to make or use a passkey for the server's
//! options, and gets the answer the server reads. The call runs in the Kotlin plugin (`android/`); the origin the server
//! checks is the app's own, `android:apk-key-hash:`, from its signing certificate (see the server's `android_origin`).

use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

#[cfg(target_os = "android")]
use serde::{Deserialize, Serialize};
#[cfg(target_os = "android")]
use tauri::{plugin::PluginHandle, AppHandle, Manager};

#[cfg(target_os = "android")]
pub struct Passkey<R: Runtime>(PluginHandle<R>);

/// The plugin, to add to the app's builder. On other systems it does nothing.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("passkey")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                let handle = _api.register_android_plugin("fr.beelot.passkey", "PasskeyPlugin")?;
                _app.manage(Passkey(handle));
            }
            Ok(())
        })
        .build()
}

#[cfg(target_os = "android")]
#[derive(Serialize)]
struct Request {
    options: String,
}

/// The plugin's answer: `response` is the JSON the server reads.
#[cfg(target_os = "android")]
#[derive(Deserialize)]
struct Answer {
    response: String,
}

/// Makes a passkey for the sign-up options the server sent (the JSON with a `publicKey` object).
#[cfg(target_os = "android")]
pub fn create<R: Runtime>(app: &AppHandle<R>, options: String) -> Result<String, String> {
    let plugin = app.state::<Passkey<R>>();
    plugin
        .0
        .run_mobile_plugin::<Answer>("create", Request { options })
        .map(|answer| answer.response)
        .map_err(|error| error.to_string())
}

/// Signs in with a passkey for the sign-in options the server sent.
#[cfg(target_os = "android")]
pub fn get<R: Runtime>(app: &AppHandle<R>, options: String) -> Result<String, String> {
    let plugin = app.state::<Passkey<R>>();
    plugin
        .0
        .run_mobile_plugin::<Answer>("get", Request { options })
        .map(|answer| answer.response)
        .map_err(|error| error.to_string())
}
