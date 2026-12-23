import { test } from "vitest";
import assert from "node:assert/strict";
import { ALL_THEMES, LOCKED_THEMES, unlockedThemes, readUnlockedThemes, saveUnlockedThemes, THEMES } from "$lib/models/prefs";
import { KEYS } from "$lib/storage";
import { attachmentName, canConfirmDelete, DAY_NIGHT_THEMES, hasDayNight, isReviewedLanguage, themesByFamily, THEME_FAMILIES } from "$lib/models/me";

const memory = () => {
  const data = new Map<string, string>();
  return { getItem: (k: string) => data.get(k) ?? null, setItem: (k: string, v: string) => data.set(k, v) };
};

test("each theme of the game sits under exactly one family", () => {
  const listed = THEME_FAMILIES.flatMap((family) => family.themes);
  assert.deepEqual([...listed].sort(), [...ALL_THEMES].sort());
  assert.equal(new Set(listed).size, listed.length);
});

test("the families are Club, Hive and Café, in that order", () => {
  assert.deepEqual(
    themesByFamily().map((family) => family.family),
    ["club", "hive", "cafe"]
  );
  assert.deepEqual(themesByFamily()[0].themes, ["comic", "classic-green"]);
});

test("only Club Honey has a Day version for now", () => {
  assert.deepEqual(DAY_NIGHT_THEMES, ["comic"]);
  assert.equal(hasDayNight("comic"), true);
  for (const theme of ALL_THEMES.filter((theme) => theme !== "comic")) assert.equal(hasDayNight(theme), false);
});

test("the export keeps the file name the server gives", () => {
  assert.equal(attachmentName('attachment; filename="beelot-export-2026.json"'), "beelot-export-2026.json");
  assert.equal(attachmentName(null), "beelot-data.json");
  assert.equal(attachmentName("attachment"), "beelot-data.json");
});

test("deletion needs the word, in capitals, with the spaces at its ends ignored", () => {
  assert.equal(canConfirmDelete("DELETE", "DELETE"), true);
  assert.equal(canConfirmDelete("  delete ", "DELETE"), true);
  assert.equal(canConfirmDelete("DELET", "DELETE"), false);
  assert.equal(canConfirmDelete("", "DELETE"), false);
});

test("a guest with no goals ledger keeps only the unlocks remembered on the device", () => {
  assert.deepEqual(unlockedThemes(null), []);
  assert.deepEqual(unlockedThemes(null, ["ruby"]), ["ruby"]);
  assert.deepEqual(unlockedThemes(undefined, ["banana"]), []);
});

test("a ledger that reaches a total unlocks its theme", () => {
  const ledger = { won: 1, played: 0 } as any;
  assert.deepEqual(unlockedThemes(ledger), ["forest"]);
  assert.equal(LOCKED_THEMES.forest.count, 1);
});

test("stored unlocks survive a round trip and ignore unknown themes", () => {
  const storage = memory();
  saveUnlockedThemes(storage as any, ["forest", "not-a-theme"]);
  assert.deepEqual(readUnlockedThemes(storage as any), ["forest"]);
});

test("the Me storage keys keep their stored names", () => {
  assert.equal(KEYS.theme, "beelot.theme");
  assert.equal(KEYS.unlockedThemes, "beelot.unlocked-themes");
  assert.equal(KEYS.textSize, "beelot.text-size");
  assert.equal(KEYS.avatar, "beelot.avatar");
  assert.equal(KEYS.cardFaces, "beelot.card-faces");
  assert.equal(THEMES[0], "comic");
});

test("the privacy text is reviewed in English, French and Dutch only", () => {
  assert.equal(isReviewedLanguage("fr"), true);
  assert.equal(isReviewedLanguage("nl"), true);
  assert.equal(isReviewedLanguage("de"), false);
});
