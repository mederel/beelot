import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";
import { language, loadLanguage } from "$lib/i18n/i18n.svelte";

// In the app shell the page is drawn under the status bar and the navigation bar (ADR-010): the class tells the CSS to keep clear.
if ("__TAURI_INTERNALS__" in window || "__TAURI__" in window) document.documentElement.classList.add("in-app");

// The dictionary of the language comes first, so the first frame is already translated.
await loadLanguage(language()).catch(() => {});
mount(App, { target: document.getElementById("app")! });
