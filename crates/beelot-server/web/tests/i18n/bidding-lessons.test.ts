// The bidding lessons' texts (US-244): every reason the server sends has a text, every text exists in every language,
// none is too long for the coach panel, and the call coach says what the server asked for.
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
import type { TutorialInfo } from "$lib/api/types";
import { BID_LESSONS, BID_WHY, BID_WHY_NOT, callCoachLines, callKeyOf, nextBiddingLesson } from "$lib/models/coach";

const dictionaries: Record<string, Dictionary> = { fr, nl, de, it: italian, bg, hy, el, ar };
const LONGEST = 200;

function codes(enumName: string): string[] {
  const source = readFileSync(resolve(process.cwd(), "../../beelot-game/src/bot/hints.rs"), "utf8");
  const body = source.match(new RegExp(`pub enum ${enumName} \\{([\\s\\S]*?)\\n\\}`))?.[1] ?? "";
  const variants = [...body.matchAll(/^ {4}([A-Z][A-Za-z]*),/gm)].map((match) => match[1]);
  return variants.map((variant) => variant.replace(/(?<=.)([A-Z])/g, "_$1").toUpperCase());
}

const texts: Record<string, string> = {
  ...BID_WHY,
  ...BID_WHY_NOT,
  "your call": "Your call: {0}.",
  "played by the bots": "Played by the bots: {0} · your side {1}, the opponents {2}.",
  "section title": "Bidding lessons"
};
for (const lesson of BID_LESSONS) {
  texts[`lesson ${lesson.id} title`] = lesson.title;
  texts[`lesson ${lesson.id} goal`] = lesson.goal;
}

const tutorial: TutorialInfo = {
  lesson: "how-high",
  lessonDone: false,
  callCoach: {
    progress: { step: 0, steps: 1, number: 4, lessons: 6 },
    call: { type: "contract", value: 100, suit: "CLUBS" },
    why: "BID_HAND_VALUE",
    others: [
      { call: { type: "pass" }, whyNot: "HAND_IS_STRONG_ENOUGH" },
      { call: { type: "contract", value: 120, suit: "CLUBS" }, whyNot: "TOO_HIGH" }
    ]
  }
};

describe("the bidding lessons' texts", () => {
  test("every reason the server sends has a text, and none is left over", () => {
    assert.deepEqual(Object.keys(BID_WHY).sort(), codes("AuctionReason").sort());
    assert.deepEqual(Object.keys(BID_WHY_NOT).sort(), codes("WhyNotCall").sort());
  });

  test("the lessons are the server's six, three per variant", () => {
    const source = readFileSync(resolve(process.cwd(), "../../beelot-table/src/tutorial.rs"), "utf8");
    const ids = [...source.matchAll(/BiddingLesson \{\s+id: "([a-z-]+)",\s+variant: Variant::(\w+)/g)].map((match) => [match[1], match[2].toUpperCase()]);
    assert.deepEqual(
      ids,
      BID_LESSONS.map((lesson) => [lesson.id, lesson.variant])
    );
    assert.equal(BID_LESSONS.filter((lesson) => lesson.variant === "CLASSIC").length, 3);
  });

  test("every text is translated in every language, and fits the panel", () => {
    for (const [lang, dictionary] of Object.entries(dictionaries)) {
      for (const [name, text] of Object.entries(texts)) {
        const translation = dictionary[text];
        assert.ok(typeof translation === "string" && translation.length > 0, `${lang}: no translation for ${name}`);
        assert.ok((translation as string).length <= LONGEST, `${lang} ${name}: ${(translation as string).length} characters`);
      }
    }
  });

  test("a translation keeps the placeholders of its English text", () => {
    for (const [lang, dictionary] of Object.entries(dictionaries)) {
      for (const [name, text] of Object.entries(texts)) {
        const wanted = [...text.matchAll(/\{\d\}/g)].map((match) => match[0]).sort();
        const found = [...String(dictionary[text]).matchAll(/\{\d\}/g)].map((match) => match[0]).sort();
        assert.deepEqual(found, wanted, `${lang} ${name}`);
      }
    }
  });
});

describe("the call coach", () => {
  test("it names the call, gives its reason and explains the call the player tapped", () => {
    const tapped = callKeyOf({ type: "pass" });
    const lines = callCoachLines(tutorial, tapped)!;
    assert.equal(lines.heading.number, 4);
    assert.equal(lines.heading.title, "How high to bid");
    assert.ok(lines.instruction.includes("100"), lines.instruction);
    assert.ok(lines.why.includes("100"), lines.why);
    assert.equal(lines.tapped, BID_WHY_NOT.HAND_IS_STRONG_ENOUGH);
    assert.equal(callCoachLines(tutorial, null)!.tapped, null);
  });

  test("a table without a call coach has no lines", () => {
    assert.equal(callCoachLines({ lessonDone: false }, null), null);
  });

  test("the lessons follow each other, the last one ends the chain", () => {
    assert.equal(nextBiddingLesson("take-the-card"), "pass-weak-hand");
    assert.equal(nextBiddingLesson("coinche"), null);
    assert.equal(nextBiddingLesson("what-is-a-trick"), null);
  });
});
