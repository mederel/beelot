// US-227: a landing page's "Play now" opens the app in its language (`/play/bot?lang=nl`).
import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test, vi } from "vitest";

async function start(url: string) {
  history.replaceState(null, "", url);
  vi.resetModules();
  return import("$lib/i18n/i18n.svelte");
}

describe("the language of a link", () => {
  beforeEach(() => localStorage.clear());
  afterEach(() => {
    localStorage.clear();
    history.replaceState(null, "", "/");
  });

  test("?lang= of a known language becomes the language, is kept, and leaves the address", async () => {
    const i18n = await start("/play/bot?lang=nl&x=1#top");
    assert.equal(i18n.language(), "nl");
    assert.equal(localStorage.getItem("beelot.language"), "nl");
    assert.equal(location.pathname, "/play/bot");
    assert.equal(location.search, "?x=1");
    assert.equal(location.hash, "#top");
  });

  test("the link's language wins over one chosen before", async () => {
    localStorage.setItem("beelot.language", "fr");
    const i18n = await start("/play/bot?lang=ar");
    assert.equal(i18n.language(), "ar");
    assert.equal(localStorage.getItem("beelot.language"), "ar");
  });

  test("an unknown language is ignored and dropped from the address", async () => {
    localStorage.setItem("beelot.language", "de");
    const i18n = await start("/play/bot?lang=xx");
    assert.equal(i18n.language(), "de");
    assert.equal(location.search, "");
  });

  test("without the parameter, the stored language or French", async () => {
    assert.equal((await start("/play/bot")).language(), "fr");
    localStorage.setItem("beelot.language", "it");
    assert.equal((await start("/")).language(), "it");
  });
});
