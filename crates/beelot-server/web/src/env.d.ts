// Set at build time (vite.config.ts): true only in the app build (vite build --mode app), so the web build leaves the app code out.
declare const __APP_BUILD__: boolean;
// The app build's version (apps/shell/tauri.conf.json) and its server address (VITE_BEELOT_API_BASE, set by CI); both are
// empty in the web build.
declare const __APP_VERSION__: string;
declare const __API_BASE__: string;
