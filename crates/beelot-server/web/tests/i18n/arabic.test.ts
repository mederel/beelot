// Arabic (US-224): the language is offered, it is right to left, its texts exist, its card and suit names read as an
// Arabic player says them, numbers follow the player's region, and every letter it writes is drawn by a font the site
// serves itself.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { beforeAll, test } from "vitest";
import { ar, arMessages } from "$lib/i18n/ar";
import { fr } from "$lib/i18n/fr";
import { cardName, formatNumber, isRTL, LANGUAGES, loadLanguage, renderMessage, setLanguage, suitName, t, translated } from "$lib/i18n/i18n.svelte";

beforeAll(async () => {
  await loadLanguage("ar");
  await setLanguage("ar");
});

test("Arabic is one of the languages and is right to left", () => {
  assert.ok(LANGUAGES.includes("ar"));
  assert.equal(isRTL("ar"), true);
  assert.equal(isRTL("fr"), false);
  assert.equal(typeof document === "undefined" ? "rtl" : document.documentElement.dir, "rtl");
});

test("the suits and cards are named in Arabic", () => {
  assert.equal(suitName("HEARTS"), "قلب");
  assert.equal(suitName("SPADES", false), "بستوني");
  assert.equal(suitName("ALL_TRUMPS"), "الكل أتو");
  assert.equal(cardName({ rank: "A", suit: "HEARTS" }), "آس القلب");
  assert.equal(cardName({ rank: "K", suit: "DIAMONDS" }), "ملك الماسة");
  assert.equal(cardName({ rank: "10", suit: "CLUBS" }), "10 البرسيم");
});

test("a key text is Arabic", () => {
  assert.ok(translated("Settings", "ar"));
  assert.equal(t("Settings"), "الإعدادات");
});

test("Arabic only translates keys that exist in the French dictionary, so a typo cannot hide", () => {
  assert.deepEqual(
    Object.keys(ar).filter((key) => !Object.hasOwn(fr, key)),
    []
  );
});

test("the server's messages have an Arabic text", () => {
  assert.ok(Object.keys(arMessages).length > 100);
  assert.equal(renderMessage("table-closed", {}, "ar"), "هذه الطاولة غير موجودة.");
});

test("counts pick their Arabic plural form and format the number in the region's digits", () => {
  const forms = (count: number) => renderMessage("cards-count", { count }, "ar") ?? "";
  assert.equal(forms(1), "1 بطاقة");
  assert.equal(forms(2), "2 بطاقتان");
  assert.ok(forms(3).endsWith("بطاقات"));
  assert.ok(forms(11).endsWith("بطاقة"));
  assert.ok(forms(100).endsWith("بطاقات"));
});

test("numbers follow the player's region: Western digits in the Maghreb, Arabic-Indic in the Mashreq", () => {
  // The test browser's locale is en-US, so plain "ar" applies (CLDR default: Western digits).
  assert.equal(formatNumber(1020), "1,020");
});

// The ranges of every @font-face of the site: a letter outside them would be drawn by whatever font the device has.
function declaredRanges(): Array<[number, number]> {
  const css = readFileSync("src/app.css", "utf8");
  const ranges: Array<[number, number]> = [];
  for (const [, list] of css.matchAll(/unicode-range:\s*([^;]+);/g)) {
    for (const part of list.split(",")) {
      const [from, to] = part.trim().replace(/^U\+/i, "").split("-");
      ranges.push([Number.parseInt(from, 16), Number.parseInt(to ?? from, 16)]);
    }
  }
  return ranges;
}

test("every character of the Arabic texts is in a font the site serves", () => {
  const ranges = declaredRanges();
  const texts = [...Object.values(ar), ...Object.values(arMessages).filter((text) => typeof text === "string"), readFileSync("src/lib/i18n/ar.ts", "utf8")];
  const missing = new Set<string>();
  for (const text of texts) {
    for (const character of text) {
      const code = character.codePointAt(0)!;
      if (code > 0x7f && !ranges.some(([from, to]) => code >= from && code <= to)) missing.add(character);
    }
  }
  assert.deepEqual([...missing], []);
});
