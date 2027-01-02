//! Sharing a file from the Android app (the game file export): the Kotlin plugin (`android/`) writes the file to the
//! app's cache folder, clears the older exports, and opens Android's share sheet on it. Other systems do nothing here:
//! the desktop keeps the browser's save.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

#[cfg(target_os = "android")]
use serde::Serialize;
#[cfg(target_os = "android")]
use tauri::{plugin::PluginHandle, AppHandle, Manager};

#[cfg(target_os = "android")]
pub struct ShareFile<R: Runtime>(PluginHandle<R>);

/// The plugin, to add to the app's builder. On other systems it does nothing.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("share-file")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                let handle = _api.register_android_plugin("fr.beelot.share", "ShareFilePlugin")?;
                _app.manage(ShareFile(handle));
            }
            Ok(())
        })
        .build()
}

#[cfg(target_os = "android")]
#[derive(Serialize)]
struct Request {
    name: String,
    data: String,
}

/// Shares `data` (base64 of the file) as `name` through Android's share sheet.
#[cfg(target_os = "android")]
pub fn share<R: Runtime>(app: &AppHandle<R>, name: String, data: String) -> Result<(), String> {
    let plugin = app.state::<ShareFile<R>>();
    plugin
        .0
        .run_mobile_plugin::<serde_json::Value>("share", Request { name, data })
        .map(|_| ())
        .map_err(|error| error.to_string())
}
