// The coach's texts (US-261): a beginner reads them without knowing the vocabulary of belote. Every reason the server can
// send has a text, every text exists in every language that has a coach, none is too long for the coach panel (a phone
// 375 px wide), and the English ones use none of the words a beginner has not been taught.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, test } from "vitest";
import { ar } from "$lib/i18n/ar";
import { bg } from "$lib/i18n/bg";
import { de } from "$lib/i18n/de";
import { el } from "$lib/i18n/el";
import { fr } from "$lib/i18n/fr";
import { hy } from "$lib/i18n/hy";
import { it as italian } from "$lib/i18n/it";
import { nl } from "$lib/i18n/nl";
import type { Dictionary } from "$lib/i18n/types";
import { LESSONS, WHY, WHY_NOT } from "$lib/models/coach";

const dictionaries: Record<string, Dictionary> = { fr, nl, de, it: italian, bg, hy, el, ar };

// What fits the coach panel at 375×667 without pushing the hand off the screen: two or three short lines.
const LONGEST = 170;
// Words of the trade the coach must not use without saying what they mean.
const JARGON = [/\bmaster\b/i, /\bdeclarer\b/i, /\bovertrump/i, /\bvoid\b/i, /\bsuit led\b/i];

// The server's codes are the variants of its two enums, as SCREAMING_SNAKE_CASE (`serde(rename_all)`).
function codes(enumName: string): string[] {
  const source = readFileSync(resolve(process.cwd(), "../../beelot-game/src/bot/hints.rs"), "utf8");
  const body = source.match(new RegExp(`pub enum ${enumName} \\{([\\s\\S]*?)\\n\\}`))?.[1] ?? "";
  const variants = [...body.matchAll(/^ {4}([A-Z][A-Za-z]*),/gm)].map((match) => match[1]);
  return variants.map((variant) => variant.replace(/(?<=.)([A-Z])/g, "_$1").toUpperCase());
}

const texts: Record<string, string> = { ...WHY, ...WHY_NOT };
for (const lesson of LESSONS) {
  texts[`lesson ${lesson.id} title`] = lesson.title;
  texts[`lesson ${lesson.id} goal`] = lesson.goal;
}

describe("the coach's texts", () => {
  test("the server's codes are found in its source", () => {
    assert.ok(codes("CardReason").length >= 9);
    assert.ok(codes("WhyNot").length >= 12);
  });

  test("every reason the server sends has a text", () => {
    for (const code of codes("CardReason")) assert.ok(WHY[code], `CardReason ${code} has no text`);
    for (const code of codes("WhyNot")) assert.ok(WHY_NOT[code], `WhyNot ${code} has no text`);
  });

  test("no text is left for a code the server no longer sends", () => {
    assert.deepEqual(Object.keys(WHY).sort(), codes("CardReason").sort());
    assert.deepEqual(Object.keys(WHY_NOT).sort(), codes("WhyNot").sort());
  });

  test("every text is translated in every language", () => {
    for (const [lang, dictionary] of Object.entries(dictionaries)) {
      for (const [name, text] of Object.entries(texts)) {
        assert.ok(dictionary[text], `${lang}: no translation for ${name}`);
      }
    }
  });

  test("no text is too long for the coach panel, in any language", () => {
    for (const [name, text] of Object.entries(texts)) assert.ok(text.length <= LONGEST, `en ${name}: ${text.length} characters`);
    for (const [lang, dictionary] of Object.entries(dictionaries)) {
      for (const [name, text] of Object.entries(texts)) {
        const translation = dictionary[text] ?? "";
        assert.ok(translation.length <= LONGEST, `${lang} ${name}: ${translation.length} characters`);
      }
    }
  });

  test("the English texts use no unexplained jargon", () => {
    for (const [name, text] of Object.entries(texts)) {
      for (const word of JARGON) assert.ok(!word.test(text), `${name}: "${text}" uses ${word}`);
    }
  });
});
