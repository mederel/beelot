// German (US-220): the language is offered, every text of the page is translated, it is written as in Switzerland (no
// sharp s), its Schieber texts use the words of the Swiss tables, and its Swiss cards are named as German Jass players say
// them.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { afterAll, beforeAll, test } from "vitest";
import { setDeck } from "$lib/cards/faces.svelte";
import { de, deMessages } from "$lib/i18n/de";
import { fr } from "$lib/i18n/fr";
import { cardName, LANGUAGES, loadLanguage, renderMessage, setLanguage, suitName, t } from "$lib/i18n/i18n.svelte";

beforeAll(async () => {
  await loadLanguage("de");
  await setLanguage("de");
});
afterAll(() => setDeck(null, "french"));

test("German is one of the languages", () => {
  assert.ok(LANGUAGES.includes("de"));
});

test("every text of the page has a German translation, and only texts that exist", () => {
  assert.deepEqual(
    Object.keys(fr).filter((key) => !Object.hasOwn(de, key)),
    []
  );
  assert.deepEqual(
    Object.keys(de).filter((key) => !Object.hasOwn(fr, key)),
    []
  );
});

test("German is written as in Switzerland, without the sharp s", () => {
  const texts = [...Object.values(de), ...Object.values(deMessages).filter((text) => typeof text === "string"), readFileSync("src/lib/i18n/de.ts", "utf8")];
  assert.deepEqual(
    texts.filter((text) => (text as string).includes("ß")),
    []
  );
  assert.equal(t("Close"), "Schliessen");
});

test("the Schieber texts use the words of the Swiss tables", () => {
  const schieber = [
    t("Schieber variant"),
    t("Push to your partner"),
    t(
      "Schieber, the Swiss Jass, deals nine cards of a 36-card deck to each of four players, the partners facing each other. Forehand, left of the dealer (in the first deal, whoever holds the 7 of clubs), chooses the trump suit, Obenabe (no trumps, the ace high) or Undenufe (no trumps, the six high), or pushes the choice to their partner, who must then choose. Forehand leads. In trumps the jack and the nine rank highest; the 10 ranks below the queen. A player may always trump instead of following, may not undertrump, and need not play the jack of trumps when it is their only trump."
    )
  ].join(" ");
  for (const word of ["Schieber", "Schieben", "Obenabe", "Undenufe", "Trumpf"]) assert.match(schieber, new RegExp(word), word);
  assert.match(t("North–South: {0} card points + {1} last trick + {2} Weis + {3} Stöck. East–West: {4} card points + {5} last trick + {6} Weis + {7} Stöck."), /Weis.*Stöck/);
  assert.equal(renderMessage("declared-stoeck", { name: "Urs" }, "de"), "Urs meldet Stöck.");
  assert.equal(renderMessage("auction-chooses", { name: "Urs", trump: "BOTTOM_UP" }, "de"), "Urs sagt Undenufe an.");
});

test("the French cards are named in German, the Swiss cards as German Jass players say them", () => {
  setDeck(null, "french");
  assert.equal(suitName("HEARTS"), "Herz");
  assert.equal(cardName({ rank: "J", suit: "HEARTS" }), "Herz-Bube");
  setDeck("SCHIEBER", "swiss");
  assert.equal(suitName("HEARTS"), "Schellen");
  assert.equal(suitName("DIAMONDS"), "Schilten");
  assert.equal(suitName("SPADES"), "Eicheln");
  assert.equal(suitName("CLUBS"), "Rosen");
  assert.equal(cardName({ rank: "J", suit: "HEARTS" }), "Schellen-Under");
  assert.equal(cardName({ rank: "Q", suit: "CLUBS" }), "Rosen-Ober");
  assert.equal(cardName({ rank: "10", suit: "SPADES" }), "Eicheln-Banner");
  assert.equal(cardName({ rank: "A", suit: "DIAMONDS" }), "Schilten-Ass");
});
