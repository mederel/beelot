// US-268: a quick match gives up a private seat only when the player says so.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";

let calls: string[] = [];
let fail = false;
let close: () => void = () => {};

const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });
const moves = () => calls.filter((url) => url.startsWith("/api/tables") || url.startsWith("/api/matchmaking"));

beforeEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  calls = [];
  fail = false;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => {
      calls.push(String(url));
      if (url === "/api/matchmaking/quick-match") return fail ? json({}, 500) : json({ tableId: "p2", playerToken: "tok" });
      return json({});
    })
  );
  window.scrollTo = vi.fn() as never;
  window.matchMedia = ((query: string) => ({ matches: query.includes("reduce"), media: query, addEventListener() {}, removeEventListener() {} })) as never;
  vi.resetModules();
});

afterEach(() => {
  close();
  close = () => {};
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

async function show(seated: boolean) {
  if (seated) sessionStorage.setItem("beelot.private-table-session", JSON.stringify({ tableId: "p1", playerToken: "old" }));
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  await i18n.setLanguage("en");
  const { flushSync, mount, unmount } = await import("svelte");
  const { default: Public } = await import("../../src/pages/Public.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(Public, { target });
  close = () => unmount(app);
  flushSync();
  const find = target.querySelector<HTMLButtonElement>('form button[type="submit"]')!;
  const submit = () => {
    target.querySelector("form")!.dispatchEvent(new SubmitEvent("submit", { cancelable: true }));
    flushSync();
  };
  const press = (label: string) => {
    [...document.querySelectorAll<HTMLButtonElement>("dialog button")].find((button) => button.textContent?.includes(label))!.click();
    flushSync();
  };
  return { target, find, submit, press };
}

test("with a private seat it asks first, and keeping the table calls nothing", async () => {
  const { find, submit, press } = await show(true);
  submit();
  assert.ok(document.querySelector("dialog[open]"), "no question");
  assert.deepEqual(moves(), []);
  press("Keep current table");
  assert.deepEqual(moves(), []);
  assert.equal(find.disabled, false);
  assert.ok(sessionStorage.getItem("beelot.private-table-session"));
});

test("leaving runs leave, forget and quick match once", async () => {
  const { submit, press } = await show(true);
  submit();
  press("Leave and find a game");
  await vi.waitFor(() => assert.equal(moves().length, 2));
  assert.deepEqual(moves(), ["/api/tables/p1/actions", "/api/matchmaking/quick-match"]);
  await vi.waitFor(() => assert.match(sessionStorage.getItem("beelot.private-table-session") ?? "", /p2/));
});

test("without a seat it goes straight to quick match, and an error frees the button", async () => {
  fail = true;
  const { find, submit } = await show(false);
  submit();
  assert.ok(!document.querySelector("dialog[open]"));
  await vi.waitFor(() => assert.equal(moves().length, 1));
  await vi.waitFor(() => assert.equal(find.disabled, false));
});
