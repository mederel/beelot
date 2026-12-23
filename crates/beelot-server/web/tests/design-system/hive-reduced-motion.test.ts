// US-279: behaviour under reduced motion for the Hive themes. When the system asks for less motion, Neon, Ruby and Gold
// must leave the full-effects level, so the dealt cards and the glow stop travelling (the CSS gates on data-effects="full").
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";

const HIVE_KEYS = ["midnight", "ruby", "gilded"] as const;

function systemAsks(reduces: boolean) {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: reduces && query.includes("reduce"),
    media: query,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
    onchange: null,
    dispatchEvent: () => false,
  }));
}

beforeEach(() => {
  localStorage.clear();
  delete document.documentElement.dataset.effects;
  delete document.documentElement.dataset.theme;
});

afterEach(() => {
  vi.unstubAllGlobals();
});

for (const key of HIVE_KEYS) {
  test(`${key}: the system asking for less motion takes the effects off full`, async () => {
    localStorage.setItem("beelot.theme", key);
    systemAsks(true);
    vi.resetModules();
    const { settings, applySettings, motionFull } = await import("$lib/stores/settings.svelte");
    applySettings();
    assert.notEqual(settings.effects, "full");
    assert.equal(motionFull(), false);
    assert.notEqual(document.documentElement.dataset.effects, "full");
  });

  test(`${key}: without the system request, full effects stay on`, async () => {
    localStorage.setItem("beelot.theme", key);
    systemAsks(false);
    vi.resetModules();
    const { settings, applySettings, motionFull } = await import("$lib/stores/settings.svelte");
    applySettings();
    assert.equal(settings.effects, "full");
    assert.equal(motionFull(), true);
  });
}
