// Greek (US-217): the language is offered, its Pilotta texts exist, its card and suit names read as a Greek or Cypriot
// player says them, and every letter it writes is drawn by a font the site serves itself.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { beforeAll, test } from "vitest";
import { el, elMessages } from "$lib/i18n/el";
import { fr } from "$lib/i18n/fr";
import { cardName, LANGUAGES, loadLanguage, renderMessage, setLanguage, suitName, t, translated } from "$lib/i18n/i18n.svelte";

beforeAll(async () => {
  await loadLanguage("el");
  await setLanguage("el");
});

test("Greek is one of the languages", () => {
  assert.ok(LANGUAGES.includes("el"));
});

test("every Pilotta text has a Greek translation, in the Greek game terms", () => {
  for (const text of ["Pilotta", "Pilotta variant", "Pilotta rules", "Cyprus", "Vida (Greece)", "Double", "Redouble", "Vida", "Kontra vida", "Third vida", "Fourth vida"]) {
    assert.ok(translated(text, "el"), text);
  }
  assert.equal(t("Pilotta"), "Πιλόττα");
  assert.equal(t("Double"), "Κλειστό");
  assert.equal(t("Kontra vida"), "Κόντρα βίδα");
  assert.equal(renderMessage("call-vida", {}, "el"), "Βίδα!");
  assert.equal(renderMessage("declared-repilotta", { name: "Eleni" }, "el"), "Eleni δηλώνει Ρε-Πιλόττα: 20 πόντοι μπόνους.");
});

test("the suits and cards are named in Greek", () => {
  assert.equal(suitName("HEARTS"), "Κούπα");
  assert.equal(suitName("SPADES", false), "μπαστούνι");
  assert.equal(cardName({ rank: "K", suit: "HEARTS" }), "Ρήγας κούπα");
  assert.equal(cardName({ rank: "10", suit: "CLUBS" }), "10 σπαθί");
});

test("Greek only translates keys that exist in the French dictionary, so a typo cannot hide", () => {
  assert.deepEqual(
    Object.keys(el).filter((key) => !Object.hasOwn(fr, key)),
    []
  );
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

test("every character of the Greek texts is in a font the site serves", () => {
  const ranges = declaredRanges();
  const texts = [...Object.values(el), ...Object.values(elMessages).filter((text) => typeof text === "string"), readFileSync("src/lib/i18n/el.ts", "utf8")];
  const missing = new Set<string>();
  for (const text of texts) {
    for (const character of text as string) {
      const code = character.codePointAt(0) ?? 0;
      // Symbols such as ⚡ and ✓ are the English texts' own, drawn by the device's symbol font in every language.
      if (code < 0x20 || /\p{S}/u.test(character)) continue;
      if (!ranges.some(([from, to]) => code >= from && code <= to)) missing.add(`U+${code.toString(16).toUpperCase().padStart(4, "0")} ${character}`);
    }
  }
  assert.deepEqual([...missing], []);
});

test("the Greek font is served by the site, from no other origin", () => {
  const css = readFileSync("src/app.css", "utf8");
  const face = css.slice(css.indexOf('font-family: "Noto Sans Greek"'));
  assert.match(face, /url\("@fontsource-variable\/noto-sans\/files\/noto-sans-greek-[^"]+\.woff2"\)/);
  assert.doesNotMatch(css, /url\("?https?:/);
});
