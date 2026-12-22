// US-275: without a connection the course is listed but its lessons wait, and a table's address is the offline page.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, test, vi } from "vitest";
import { connection } from "$lib/stores/connection.svelte";
import OfflinePage from "$lib/features/play/OfflinePage.svelte";
import Tutorial from "../../src/pages/Tutorial.svelte";

let app: Record<string, unknown> | null = null;

beforeEach(() => {
  localStorage.clear();
  localStorage.setItem("beelot.language", "en");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => Promise.reject(new TypeError("offline")))
  );
  connection.offline = true;
});

afterEach(() => {
  if (app) unmount(app);
  app = null;
  connection.offline = false;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

test("the lessons are listed, their buttons disabled with the reason", () => {
  app = mount(Tutorial, { target: document.body });
  flushSync();
  const buttons = [...document.querySelectorAll<HTMLButtonElement>("li button")];
  assert.ok(buttons.length >= 12);
  assert.ok(buttons.every((button) => button.disabled));
  assert.match(document.body.textContent ?? "", /The lessons need a connection/);
});

test("the offline page offers Play, Learn, Docs and Retry", () => {
  app = mount(OfflinePage, { target: document.body });
  flushSync();
  const links = [...document.querySelectorAll("a")].map((link) => link.getAttribute("href"));
  assert.ok(links.includes("/") && links.includes("/tutorial"));
  assert.ok(links.includes("https://github.com/mederel/beelot/tree/main/pages/docs"));
  assert.match(document.body.textContent ?? "", /Retry/);
});
