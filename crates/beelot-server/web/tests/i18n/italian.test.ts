// Italian (US-220): the language is offered, every text of the page is translated, and its Swiss cards are named as the
// players of Ticino say them.
import assert from "node:assert/strict";
import { afterAll, beforeAll, test } from "vitest";
import { setDeck } from "$lib/cards/faces.svelte";
import { fr } from "$lib/i18n/fr";
import { it as italian } from "$lib/i18n/it";
import { cardName, LANGUAGES, loadLanguage, renderMessage, setLanguage, suitName, t } from "$lib/i18n/i18n.svelte";

beforeAll(async () => {
  await loadLanguage("it");
  await setLanguage("it");
});
afterAll(() => setDeck(null, "french"));

test("Italian is one of the languages", () => {
  assert.ok(LANGUAGES.includes("it"));
});

test("every text of the page has an Italian translation, and only texts that exist", () => {
  assert.deepEqual(
    Object.keys(fr).filter((key) => !Object.hasOwn(italian, key)),
    []
  );
  assert.deepEqual(
    Object.keys(italian).filter((key) => !Object.hasOwn(fr, key)),
    []
  );
});

test("the Schieber texts keep the Swiss Jass words", () => {
  assert.equal(t("Schieber"), "Schieber");
  assert.match(t("North–South: {0} card points + {1} last trick + {2} Weis + {3} Stöck. East–West: {4} card points + {5} last trick + {6} Weis + {7} Stöck."), /Weis.*Stöck/);
  assert.equal(renderMessage("auction-chooses", { name: "Gino", trump: "NO_TRUMPS" }, "it"), "Gino sceglie Obenabe.");
});

test("the French cards are named in Italian, the Swiss cards as Ticino players say them", () => {
  setDeck(null, "french");
  assert.equal(suitName("HEARTS"), "Cuori");
  assert.equal(cardName({ rank: "K", suit: "HEARTS" }), "Re di cuori");
  setDeck("SCHIEBER", "swiss");
  assert.equal(suitName("HEARTS"), "Campanelli");
  assert.equal(suitName("DIAMONDS"), "Scudi");
  assert.equal(suitName("SPADES"), "Ghiande");
  assert.equal(suitName("CLUBS"), "Rose");
  assert.equal(cardName({ rank: "J", suit: "HEARTS" }), "Under di campanelli");
  assert.equal(cardName({ rank: "10", suit: "CLUBS" }), "Banner di rose");
});
