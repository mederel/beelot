// US-275: the rules page shows one variant, the one of the address, and finds others by search.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, test } from "vitest";
import { router } from "$lib/stores/router.svelte";
import Rules from "../../src/pages/Rules.svelte";

let app: Record<string, unknown> | null = null;

beforeEach(() => {
  localStorage.clear();
  localStorage.setItem("beelot.language", "en");
});

afterEach(() => {
  if (app) unmount(app);
  app = null;
  document.body.replaceChildren();
});

function show(path: string) {
  router.path = path;
  app = mount(Rules, { target: document.body });
  flushSync();
}

test("every variant is listed, and the address chooses the one shown", () => {
  show("/rules?game=pilotta");
  assert.equal(document.querySelectorAll('a[href^="/rules?game="]').length, 11);
  assert.ok(document.querySelector('article[data-variant="pilotta"]'));
  assert.equal(document.querySelector('a[aria-current="true"]')?.getAttribute("href"), "/rules?game=pilotta");
});

test("an unknown game falls back to the one last set up", () => {
  show("/rules?game=poker");
  assert.ok(document.querySelector('article[data-variant="classic"]'));
});

test("a search narrows the variants, and says when none matches", () => {
  show("/rules");
  const input = document.querySelector<HTMLInputElement>('input[type="search"]')!;
  input.value = "roem";
  input.dispatchEvent(new Event("input", { bubbles: true }));
  flushSync();
  assert.deepEqual(
    [...document.querySelectorAll('a[href^="/rules?game="]')].map((link) => link.getAttribute("href")),
    ["/rules?game=klaverjas"]
  );
  input.value = "zzzz";
  input.dispatchEvent(new Event("input", { bubbles: true }));
  flushSync();
  assert.match(document.body.textContent ?? "", /No rule matches your search/);
});
