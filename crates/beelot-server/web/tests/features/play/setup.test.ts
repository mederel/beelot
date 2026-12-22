// US-268: one setup for every variant and mode, with only the fields that apply, remembered only once a table exists.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";
import { createRequest, SETUP_MODES, setupBlocks } from "$lib/models/setup-form";
import { defaultSetupFor, VARIANT_CATALOG } from "$lib/models/variant-catalog";

let sent: any[] = [];
let status = 201;
let close: () => void = () => {};

beforeEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  sent = [];
  status = 201;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string, options?: RequestInit) => {
      if (url !== "/api/tables") return new Response("{}", { status: 404 });
      sent.push(JSON.parse(String(options!.body)));
      return new Response(JSON.stringify(status === 201 ? { tableId: "t1", playerToken: "tok" } : {}), { status, headers: { "Content-Type": "application/json" } });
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

async function show(path: string) {
  close();
  document.body.replaceChildren();
  history.replaceState({}, "", path);
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  await i18n.setLanguage("en");
  const { router } = await import("$lib/stores/router.svelte");
  router.path = path;
  const { flushSync, mount, unmount } = await import("svelte");
  const { default: Setup } = await import("$lib/features/play/TableSetup.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(Setup, { target });
  close = () => unmount(app);
  flushSync();
  const has = (name: string) => Boolean(target.querySelector(`input[name="${name}"]`));
  const submit = () => target.querySelector("form")!.dispatchEvent(new SubmitEvent("submit", { cancelable: true }));
  return { target, router, has, submit, flushSync };
}

test("every variant and mode shows the fields that apply and asks for the table the rules describe", async () => {
  for (const entry of VARIANT_CATALOG) {
    for (const mode of SETUP_MODES) {
      localStorage.clear();
      sessionStorage.clear();
      const where = `${entry.slug} ${mode}`;
      const { target, has, submit } = await show(`/games/${entry.slug}?mode=${mode}`);
      const blocks = setupBlocks(mode, entry.variant);
      const fields = {
        "setup-difficulty": blocks.bots,
        "setup-target": blocks.target,
        "setup-players": blocks.players,
        "setup-announcements": blocks.announcements,
        "setup-all-trumps": blocks.allTrumps,
        "setup-klaverjas-rules": blocks.klaverjasRules,
        "setup-pilotta-rules": blocks.pilottaRules,
        "setup-multipliers": blocks.schieberRules,
        "setup-classic-rules": blocks.classicRules,
        playerName: blocks.owner,
        north: blocks.seats && entry.players[0] >= 3
      };
      for (const [name, wanted] of Object.entries(fields)) assert.equal(has(name), wanted, `${where}: ${name}`);
      const before = sent.length;
      submit();
      await vi.waitFor(() => assert.equal(sent.length, before + 1, where));
      const playerName = target.querySelector<HTMLInputElement>('input[name="playerName"]')?.value ?? "";
      assert.deepEqual(sent[before], createRequest(mode, { ...defaultSetupFor(entry.variant), seats: ["", "", "", ""], playerName }), where);
    }
  }
});

test("the old addresses preset their mode, and success is remembered", async () => {
  for (const [path, mode] of [
    ["/play/bot", "solo"],
    ["/play/local", "pass"],
    ["/online/private/new", "crew"]
  ]) {
    const { target } = await show(path);
    assert.equal(target.querySelector<HTMLInputElement>('input[name="setup-mode"]:checked')!.value, mode, path);
  }
  const { router, submit } = await show("/games/contree?mode=solo");
  submit();
  await vi.waitFor(() => assert.equal(router.path, "/play/bot/bidding/t1"));
  assert.equal(JSON.parse(localStorage.getItem("beelot.recent-games")!)[0].variant, "CONTREE");
});

test("a failure keeps every choice, remembers nothing and offers Retry", async () => {
  status = 500;
  const { target, submit, flushSync } = await show("/games/bela?mode=solo");
  target.querySelector<HTMLInputElement>('input[name="setup-difficulty"][value="CHALLENGING"]')!.click();
  flushSync();
  submit();
  await vi.waitFor(() => assert.ok(target.querySelector('[data-testid="retry-deal"]'), "no Retry"));
  assert.ok(target.querySelector('[role="alert"]')!.textContent!.trim());
  assert.ok(target.querySelector<HTMLInputElement>('input[name="setup-difficulty"][value="CHALLENGING"]')!.checked);
  assert.equal(localStorage.getItem("beelot.recent-games"), null);
  assert.equal(localStorage.getItem("beelot.setup.solo"), null);
});

test("the mode changes the address, the summary names game and mode, and the rules summary its values", async () => {
  const { target, router, flushSync } = await show("/games/contree");
  target.querySelector<HTMLInputElement>('input[name="setup-mode"][value="pass"]')!.click();
  flushSync();
  assert.equal(router.path, "/games/contree?mode=pass");
  assert.match(target.querySelector('[data-testid="chosen"]')!.textContent!, /Contrée.*Pass and play/s);
  assert.match(target.querySelector("details summary")!.textContent!, /Announcements: On/);
  assert.ok(!target.querySelector("details")!.open);
  assert.ok(target.querySelector('a[href="/games"]'), "no Change");
  assert.equal(target.querySelectorAll(".btn.primary").length, 1);
});
