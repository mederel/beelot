// The settings store: what the player chose is read from the same `beelot.*` keys as before the redesign, written back
// when it changes, mirrored on <html> for the stylesheet, and a blocked storage never breaks a choice.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";

async function load(stored: Record<string, string> = {}) {
  localStorage.clear();
  for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
  vi.resetModules();
  return import("$lib/stores/settings.svelte");
}

afterEach(() => {
  vi.unstubAllGlobals();
});

beforeEach(() => {
  localStorage.clear();
  delete document.documentElement.dataset.effects;
  delete document.documentElement.dataset.pace;
  delete document.documentElement.dataset.theme;
});

test("nothing stored gives the defaults: full effects, normal pace, the Club Honey theme, everything on", async () => {
  const { settings } = await load();
  assert.equal(settings.effects, "full");
  assert.equal(settings.pace, "normal");
  assert.equal(settings.theme, "comic");
  assert.deepEqual(settings.unlocked, []);
  assert.equal(settings.sound, true);
  assert.equal(settings.reactions, true);
  assert.equal(settings.botComments, true);
  assert.equal(settings.notifications, false, "notifications are opt-in");
  assert.equal(settings.confirmPlay, false, "a single tap plays unless the player asks to confirm");
  assert.equal(settings.vibration, true);
});

test("stored choices are read, and the older reduce-motion setting becomes the reduced level", async () => {
  const stored = await load({ "beelot.effects": "off", "beelot.pace": "quick", "beelot.sound-enabled": "false", "beelot.bot-comments": "false", "beelot.confirm-play": "true" });
  assert.equal(stored.settings.effects, "off");
  assert.equal(stored.settings.confirmPlay, true);
  assert.equal(stored.settings.pace, "quick");
  assert.equal(stored.settings.sound, false);
  assert.equal(stored.settings.botComments, false);
  const legacy = await load({ "beelot.reduced-motion": "true" });
  assert.equal(legacy.settings.effects, "reduced");
});

test("a locked theme is only used once it is unlocked", async () => {
  assert.equal((await load({ "beelot.theme": "ruby" })).settings.theme, "comic");
  assert.equal((await load({ "beelot.theme": "ruby", "beelot.unlocked-themes": '["ruby"]' })).settings.theme, "ruby");
});

test("applySettings mirrors the look on the root element", async () => {
  const { applySettings } = await load({ "beelot.effects": "reduced", "beelot.pace": "relaxed", "beelot.theme": "midnight" });
  applySettings();
  assert.equal(document.documentElement.dataset.effects, "reduced");
  assert.equal(document.documentElement.dataset.pace, "relaxed");
  assert.equal(document.documentElement.dataset.theme, "midnight");
});

test("the text size is normal by default and a stored size is applied at start", async () => {
  const fresh = await load({});
  fresh.applySettings();
  assert.equal(fresh.settings.textSize, "normal");
  assert.equal(document.documentElement.dataset.textSize, "normal");
  const stored = await load({ "beelot.text-size": "large" });
  stored.applySettings();
  assert.equal(document.documentElement.dataset.textSize, "large");
});

test("each setter updates the store, the storage and the root element", async () => {
  const s = await load({ "beelot.reduced-motion": "true" });
  s.setEffects("off");
  assert.equal(s.settings.effects, "off");
  assert.equal(localStorage.getItem("beelot.effects"), "off");
  assert.equal(localStorage.getItem("beelot.reduced-motion"), null, "the older key is dropped");
  assert.equal(document.documentElement.dataset.effects, "off");
  s.setPace("quick");
  assert.equal(localStorage.getItem("beelot.pace"), "quick");
  assert.equal(document.documentElement.dataset.pace, "quick");
  s.setTextSize("extra-large");
  assert.equal(localStorage.getItem("beelot.text-size"), "extra-large");
  assert.equal(document.documentElement.dataset.textSize, "extra-large");
  s.setTheme("sunset");
  assert.equal(localStorage.getItem("beelot.theme"), "sunset");
  assert.equal(document.documentElement.dataset.theme, "sunset");
  s.setMusic(true);
  assert.equal(localStorage.getItem("beelot.music-enabled"), "true");
  s.setMusicVolume("high");
  assert.equal(localStorage.getItem("beelot.music-volume"), "high");
  s.setReactions(false);
  assert.equal(localStorage.getItem("beelot.reactions-enabled"), "false");
  s.setBotComments(false);
  assert.equal(localStorage.getItem("beelot.bot-comments"), "false");
  s.setConfirmPlay(true);
  assert.equal(s.settings.confirmPlay, true);
  assert.equal(localStorage.getItem("beelot.confirm-play"), "true");
  s.setSound(false);
  assert.equal(s.settings.sound, false);
  assert.equal(localStorage.getItem("beelot.sound-enabled"), "false");
  s.setVibrationSetting(false);
  assert.equal(localStorage.getItem("beelot.vibration"), "false");
});

test("choosing a locked theme falls back to Club Honey; unlocking makes it available and keeps a stored choice", async () => {
  const s = await load();
  s.setTheme("gilded");
  assert.equal(s.settings.theme, "comic");
  localStorage.setItem("beelot.theme", "gilded");
  s.setUnlocked(["gilded"]);
  assert.equal(s.settings.theme, "gilded");
  assert.deepEqual(JSON.parse(localStorage.getItem("beelot.unlocked-themes")!), ["gilded"]);
  assert.equal(document.documentElement.dataset.theme, "gilded");
});

test("paced scales a pause by the chosen pace, and the motion helpers follow the effects level", async () => {
  const s = await load();
  assert.equal(s.paced("trickHold"), 1800);
  assert.equal(s.motionFull(), true);
  assert.equal(s.motionReduced(), false);
  s.setPace("quick");
  assert.equal(s.paced("trickHold"), 900);
  s.setEffects("reduced");
  assert.equal(s.motionFull(), false);
  assert.equal(s.motionReduced(), true);
});

test("a storage that refuses writes keeps the choice for the page", async () => {
  const s = await load();
  const real = localStorage;
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => real.getItem(key),
    removeItem: (key: string) => real.removeItem(key),
    setItem: () => {
      throw new DOMException("blocked", "SecurityError");
    }
  });
  s.setPace("relaxed");
  s.setReactions(false);
  assert.equal(s.settings.pace, "relaxed");
  assert.equal(s.settings.reactions, false);
});

test("notifications are opt-in: off by default, and the choice is kept under beelot.notifications", async () => {
  const s = await load();
  assert.equal(s.settings.notifications, false);
  s.setNotifications(true);
  assert.equal(s.settings.notifications, true);
  assert.equal(localStorage.getItem("beelot.notifications"), "true");
  const reloaded = await load({ "beelot.notifications": "true" });
  assert.equal(reloaded.settings.notifications, true);
  reloaded.setNotifications(false);
  assert.equal(reloaded.settings.notifications, false);
  assert.equal(localStorage.getItem("beelot.notifications"), "false");
});

test("the avatar and the card faces are chosen, kept on the device and read back (US-235)", async () => {
  const first = await load();
  assert.equal(first.settings.avatar, null);
  assert.equal(first.settings.cardFaces, "french");
  first.setAvatar("fox");
  first.setCardFaces("spanish");
  assert.equal(localStorage.getItem("beelot.avatar"), "fox");
  assert.equal(localStorage.getItem("beelot.card-faces"), "spanish");
  const again = await load({ "beelot.avatar": "fox", "beelot.card-faces": "belgian" });
  assert.equal(again.settings.avatar, "fox");
  assert.equal(again.settings.cardFaces, "belgian");
  again.setAvatar("dragon");
  assert.equal(again.settings.avatar, null, "an unknown avatar is none");
  assert.equal(localStorage.getItem("beelot.avatar"), null);
  const unknown = await load({ "beelot.avatar": "dragon", "beelot.card-faces": "tarot" });
  assert.equal(unknown.settings.avatar, null);
  assert.equal(unknown.settings.cardFaces, "french");
});

/** A matchMedia whose answer to "reduce" the test changes. */
function motionSystem(reduces: boolean) {
  const listeners = new Set<() => void>();
  const query = {
    matches: reduces,
    addEventListener: (_: string, listener: () => void) => listeners.add(listener),
    removeEventListener: (_: string, listener: () => void) => listeners.delete(listener)
  };
  vi.stubGlobal("matchMedia", () => query);
  return {
    listeners,
    ask(next: boolean) {
      query.matches = next;
      for (const listener of listeners) listener();
    }
  };
}

test("the system's request forces Reduced live, and its end gives the stored choice back", async () => {
  const system = motionSystem(false);
  const s = await load({ "beelot.effects": "full" });
  const stop = s.startMotionPreference();
  system.ask(true);
  assert.equal(s.settings.effects, "reduced");
  assert.equal(document.documentElement.dataset.effects, "reduced");
  s.setEffects("off");
  assert.equal(s.settings.effects, "reduced");
  assert.equal(localStorage.getItem("beelot.effects"), "off");
  system.ask(false);
  assert.equal(s.settings.effects, "off");
  stop();
  assert.equal(system.listeners.size, 0);
});

test("Day or Night is written and marked on the root; System marks nothing", async () => {
  const s = await load({ "beelot.color-scheme": "dark" });
  s.applySettings();
  assert.equal(document.documentElement.dataset.scheme, "dark");
  s.setColorScheme("light");
  assert.equal(localStorage.getItem("beelot.color-scheme"), "light");
  assert.equal(document.documentElement.dataset.scheme, "light");
  s.setColorScheme("system");
  assert.equal(document.documentElement.dataset.scheme, undefined);
  assert.equal(s.settings.scheme, "system");
});

test("the table's mute and the Settings switch are one stored value (US-298)", async () => {
  const s = await load({ "beelot.music-enabled": "true" });
  assert.equal(s.settings.music, true);
  // The mute on the table calls setMusic(false); the Settings switch reads settings.music from the same store.
  s.setMusic(false);
  assert.equal(s.settings.music, false);
  assert.equal(localStorage.getItem("beelot.music-enabled"), "false");
  s.setMusic(true);
  assert.equal(s.settings.music, true);
  assert.equal(localStorage.getItem("beelot.music-enabled"), "true");
});
