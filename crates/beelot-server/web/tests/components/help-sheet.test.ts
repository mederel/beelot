// The help sheet's link to the tutorial (US-251): from a table it opens the tutorial in a new tab, so that the table and its
// game stay as they are, and it says whether the course is to be started, resumed or replayed.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, test, vi } from "vitest";
import { LESSONS } from "$lib/models/coach";
import { markLessonDone } from "$lib/models/prefs";
import { help, openHelp } from "$lib/stores/sheets.svelte";
import HelpSheet from "$lib/features/learn/HelpSheet.svelte";

let app: Record<string, unknown> | null = null;

beforeEach(() => {
  localStorage.clear();
  localStorage.setItem("beelot.language", "en");
  help.open = false;
});

afterEach(() => {
  if (app) unmount(app);
  app = null;
  document.body.replaceChildren();
});

function show(options: Parameters<typeof openHelp>[0] = {}): HTMLAnchorElement | null {
  app = mount(HelpSheet, { target: document.body });
  openHelp(options);
  flushSync();
  return document.querySelector<HTMLAnchorElement>('a[href="/tutorial"]');
}

test("from a table the link opens a new tab and says that the game goes on", () => {
  const link = show({ tutorial: "tab" });
  assert.ok(link);
  assert.equal(link.target, "_blank");
  assert.match(link.rel, /noopener/);
  assert.match(document.body.textContent ?? "", /opens in a new tab: your game goes on here/);
});

test("from the home page the link stays in the page", () => {
  const link = show();
  assert.ok(link);
  assert.equal(link.getAttribute("target"), null);
  assert.doesNotMatch(document.body.textContent ?? "", /new tab/);
});

test("a tutorial table has no link to the tutorial", () => {
  assert.equal(show({ tutorial: "none" }), null);
});

test("the link starts the course, resumes it, then replays it", () => {
  assert.match(show({ tutorial: "tab" })?.textContent ?? "", /Start the 3-minute tutorial/);
  help.open = false;
  flushSync();
  markLessonDone(localStorage, LESSONS[0].id);
  openHelp({ tutorial: "tab" });
  flushSync();
  assert.match(document.querySelector('a[href="/tutorial"]')?.textContent ?? "", new RegExp(`Resume the tutorial: 1 of ${LESSONS.length} lessons done`));
  help.open = false;
  flushSync();
  for (const lesson of LESSONS) markLessonDone(localStorage, lesson.id);
  openHelp({ tutorial: "tab" });
  flushSync();
  assert.match(document.querySelector('a[href="/tutorial"]')?.textContent ?? "", /Replay the tutorial/);
});

test("from a table it shows the turn's rule, then the variant's play section first, and keeps the game", async () => {
  app = mount(HelpSheet, { target: document.body });
  openHelp({ variant: "CONTREE", rule: "Follow hearts.", tutorial: "tab" });
  flushSync();
  await vi.waitFor(() => assert.ok(document.querySelector('article[data-variant="contree"]')));
  const text = document.body.textContent ?? "";
  assert.ok(text.indexOf("Follow hearts.") >= 0 && text.indexOf("Follow hearts.") < text.indexOf("Card order"));
  const headings = [...document.querySelectorAll("article h3")].map((heading) => heading.textContent);
  assert.equal(headings[1], "Playing a card");
  const all = document.querySelector<HTMLAnchorElement>('a[href="/rules?game=contree"]');
  assert.equal(all?.target, "_blank");
});

test("Differenzler's help opens on its own rules, not on Schieber's", async () => {
  app = mount(HelpSheet, { target: document.body });
  openHelp({ variant: "DIFFERENZLER", tutorial: "tab" });
  flushSync();
  await vi.waitFor(() => assert.ok(document.querySelector('article[data-variant="differenzler"]')));
  assert.equal(document.querySelectorAll("article h3")[1]?.textContent, "Differenzler variant");
});
