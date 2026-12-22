// The built files keep fixed names, and the service worker asks the server for every one of them again (the server answers a
// 304 for an unchanged file), so that a new version is seen on the next load and never a new page with old scripts. The
// built `sw.js` runs here against a fake cache and a fake network.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { runInNewContext } from "node:vm";
import { test } from "vitest";

const staticDir = "../static";
const worker = readFileSync(join(staticDir, "sw.js"), "utf8");
const built = readdirSync(join(staticDir, "assets")).map((name) => `/assets/${name}`);

test("the build's files keep fixed names, with no hash in them", () => {
  assert.ok(built.length >= 8);
  // A hash mixes digits or capitals into its eight characters; a name such as game-feedback does not.
  for (const path of built) assert.doesNotMatch(path, /-(?=[a-z_-]{0,7}[A-Z0-9])[A-Za-z0-9_-]{8}\.[a-z0-9]+$/, path);
  assert.ok(built.includes("/assets/app.js"));
  assert.deepEqual(
    readdirSync(staticDir).filter((name) => /\.(js|css)$/.test(name)),
    // The landing pages' stylesheet (US-227) and the early colour scheme (US-255) come from public/ under their own names.
    ["landing.css", "scheme.js", "sw.js"]
  );
});

interface Reply {
  from: "cache" | "network";
  init?: unknown;
}

// Runs the built worker with a cache holding `kept` and a network that answers everything; `fire` sends it a request.
function run(kept: string[]) {
  const listeners: Record<string, (event: any) => void> = {};
  const cache = new Map<string, Reply>(kept.map((path) => [path, { from: "cache" }]));
  const network: { path: string; init?: unknown }[] = [];
  const caches = {
    open: async () => ({
      match: async (request: { url?: string } | string) => cache.get(new URL(typeof request === "string" ? request : (request.url as string), "https://beelot.test").pathname),
      put: async (request: { url?: string } | string, response: Reply) =>
        cache.set(new URL(typeof request === "string" ? request : (request.url as string), "https://beelot.test").pathname, response)
    }),
    keys: async () => [],
    delete: async () => true
  };
  const fetchStub = async (request: { url?: string } | string, init?: unknown): Promise<any> => {
    const path = new URL(typeof request === "string" ? request : (request.url as string), "https://beelot.test").pathname;
    network.push({ path, init });
    return {
      ok: true,
      clone() {
        return { from: "network", init };
      },
      from: "network",
      init
    };
  };
  runInNewContext(worker, {
    self: {
      addEventListener: (type: string, listener: (event: any) => void) => (listeners[type] = listener),
      location: { origin: "https://beelot.test" },
      clients: { claim: async () => {} },
      skipWaiting: async () => {}
    },
    caches,
    fetch: fetchStub,
    URL,
    Response: { error: () => ({ error: true }) },
    Promise
  });
  const fire = async (path: string, mode: "navigate" | "cors" = "cors"): Promise<any> => {
    let answer: Promise<any> | null = null;
    listeners.fetch({ request: { url: `https://beelot.test${path}`, method: "GET", mode }, respondWith: (promise: Promise<any>) => (answer = promise) });
    return answer ? await answer : "left to the browser";
  };
  return { fire, network, cache };
}

test("every file, built or copied, is asked from the server every time", async () => {
  const { fire, network } = run(["/", "/manifest.webmanifest", "/icon-192.png"]);
  for (const [path, mode] of [
    ["/rules", "navigate"],
    ["/manifest.webmanifest", "cors"],
    ["/icon-192.png", "cors"],
    ["/privacy-policy.json", "cors"],
    ["/assets/app.js", "cors"]
  ] as const) {
    const answer = await fire(path, mode);
    assert.equal(answer.from, "network", path);
    // Compared as text: the worker runs in a context of its own, whose objects have other prototypes.
    assert.equal(JSON.stringify(answer.init), '{"cache":"no-cache"}', path);
  }
  assert.equal(network.length, 5);
});

test("the API and the music are left to the browser", async () => {
  const { fire, network } = run([]);
  assert.equal(await fire("/api/tables"), "left to the browser");
  assert.equal(await fire("/music/comic.ogg"), "left to the browser");
  assert.deepEqual(network, []);
});

test("a landing page (US-227) is left to the browser and never replaces the kept app", async () => {
  const { fire, network } = run(["/"]);
  for (const path of ["/fr", "/nl", "/ar"]) assert.equal(await fire(path, "navigate"), "left to the browser", path);
  assert.deepEqual(network, []);
  const app = await fire("/rules", "navigate");
  assert.equal(app.from, "network", "the app's own pages still go through the worker");
});

test("no address is redirected now that the library has its page", async () => {
  assert.match(worker, /const REDIRECTS = \[\];/);
  const { fire } = run(["/"]);
  assert.equal(JSON.stringify((await fire("/games", "navigate")).init), '{"cache":"no-cache"}');
});

test("the early colour script is kept with the shell, so that a table is dark offline too", () => {
  assert.match(worker, /"\/scheme\.js"/);
});

test("Learn and Rules are kept with the shell, so that they open offline (US-275)", () => {
  for (const name of ["Rules", "Tutorial", "VariantRules"]) assert.match(worker, new RegExp(`"/assets/${name}[^"]*\\.js"`), name);
});
