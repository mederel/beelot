// The frontend's build (ADR-007): Svelte and Tailwind into ../static, with fixed file names, no inline script or style,
// and a service worker that lists every file it writes. The dev server proxies the API to the Rust server.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vitest/config";
import { serviceWorker } from "./build/service-worker.ts";
import { appAddressProblem } from "./src/lib/api/app-address.ts";

const server = process.env.BEELOT_SERVER ?? "http://localhost:8080";

// `vite build --mode app` is the app build (apps/shell, desktop and phones): the app code is switched on, and the app's
// frontend goes to its own folder. The web build (`vite build`) leaves that code out.
export default defineConfig(({ mode }) => {
  const app = mode === "app";
  // The app build connects to the server address that CI gives (VITE_BEELOT_API_BASE, ADR-014): the code fixes no address.
  // A build without a valid https address fails here, and the version is the desktop app's (apps/shell/tauri.conf.json).
  const apiBase = (process.env.VITE_BEELOT_API_BASE ?? "").replace(/\/$/, "");
  if (app) {
    const problem = appAddressProblem(apiBase);
    if (problem) throw new Error(problem);
  }
  const appVersion = app ? JSON.parse(readFileSync(new URL("../../../apps/shell/tauri.conf.json", import.meta.url), "utf8")).version : "";
  return {
    plugins: [tailwindcss(), svelte(), serviceWorker()],
    define: {
      __APP_BUILD__: JSON.stringify(app),
      __APP_VERSION__: JSON.stringify(String(appVersion)),
      __API_BASE__: JSON.stringify(app ? apiBase : "")
    },
    resolve: {
      alias: { $lib: fileURLToPath(new URL("./src/lib", import.meta.url)) },
      // The tests mount components in a DOM, so Svelte must resolve to its browser build there.
      conditions: process.env.VITEST ? ["browser"] : undefined
    },
    build: {
      outDir: app ? "../../../apps/shell/frontend" : "../static",
      emptyOutDir: true,
      target: "es2022",
      cssCodeSplit: false,
      modulePreload: { polyfill: false },
      reportCompressedSize: false,
      rolldownOptions: {
        output: {
          // Every file keeps a fixed name: nothing in the repository or in CI depends on a hash. The server tags each file
          // with a hash of its content (an ETag) and has it revalidated on every load, so an unchanged file costs a 304.
          entryFileNames: "assets/app.js",
          chunkFileNames: "assets/[name].js",
          assetFileNames: "assets/[name][extname]"
        }
      }
    },
    server: {
      proxy: {
        "/api": { target: server, changeOrigin: false },
        "/.well-known": server
      }
    },
    test: {
      environment: "happy-dom",
      // A link the router leaves to the browser must not start a real navigation (and a request) in a test.
      environmentOptions: { happyDOM: { settings: { navigation: { disableMainFrameNavigation: true } } } },
      setupFiles: ["./tests/setup.ts"],
      // The first test of a file that mounts the page loads its whole component tree.
      testTimeout: 20000,
      include: ["src/**/*.test.ts", "tests/**/*.test.{ts,js}"],
      restoreMocks: true
    }
  };
});
