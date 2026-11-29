// The Swiss faces of the Jass games (US-220): four suits of their own (bells, shields, acorns, roses for hearts,
// diamonds, spades and clubs), their names in the words of the faces, the Under, Ober and Banner, and only in a Jass game:
// a Belote table always shows the French suits, whatever the setting.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, test } from "vitest";
import PlayingCard from "$lib/cards/PlayingCard.svelte";
import Suit from "$lib/cards/Suit.svelte";
import { SWISS_SHAPES, swissKey } from "$lib/cards/suit-shapes";
import { faceSetFor, setDeck } from "$lib/cards/faces.svelte";
import { cardName, loadLanguage, rankLabel, setLanguage, suitName, suitWordMap } from "$lib/i18n/i18n.svelte";
import { splitSuitText } from "$lib/models/suit-text";
import { KEYS } from "$lib/storage";

afterEach(async () => {
  setDeck(null, "french");
  await setLanguage("en");
});

function draw(component: typeof Suit | typeof PlayingCard, props: Record<string, unknown>) {
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(component as never, { target, props });
  flushSync();
  return { target, done: () => unmount(app) };
}

test("the Swiss faces only show in a Jass game", () => {
  assert.equal(faceSetFor("CLASSIC", "swiss"), "french");
  assert.equal(faceSetFor("PILOTTA", "swiss"), "french");
  assert.equal(faceSetFor("SCHIEBER", "swiss"), "swiss");
  assert.equal(faceSetFor("SCHIEBER", "french"), "french");
  // Coiffeur (US-221) is a Jass too.
  assert.equal(faceSetFor("COIFFEUR", "swiss"), "swiss");
  assert.equal(faceSetFor(null, "swiss"), "french");
});

test("the four Swiss suits are drawn shapes of one box, pinned", () => {
  assert.deepEqual(Object.keys(SWISS_SHAPES).sort(), ["acorns", "bells", "roses", "shields"]);
  assert.deepEqual(["HEARTS", "DIAMONDS", "SPADES", "CLUBS"].map(swissKey), ["bells", "shields", "acorns", "roses"]);
  assert.equal(SWISS_SHAPES.roses.lobes.length, 5, "five petals");
  assert.equal(SWISS_SHAPES.bells.lobes.length, 1, "the round bell");
  for (const shape of Object.values(SWISS_SHAPES)) assert.match(shape.path, /^M[\d .,a-zA-Z-]+$/);
});

test("a Jass table draws the Swiss suits, a Belote table the French ones", () => {
  setDeck("SCHIEBER", "swiss");
  let drawn = draw(Suit, { suit: "HEARTS" });
  assert.equal(drawn.target.querySelector("svg")?.getAttribute("data-suit"), "bells");
  drawn.done();
  setDeck("CLASSIC", "swiss");
  drawn = draw(Suit, { suit: "HEARTS" });
  assert.equal(drawn.target.querySelector("svg")?.getAttribute("data-suit"), "hearts");
  drawn.done();
});

test("the Swiss cards are named in the words of the faces, the rank shown inside the name", async () => {
  setDeck("SCHIEBER", "swiss");
  assert.equal(suitName("HEARTS"), "Bells");
  assert.equal(rankLabel("J"), "U");
  assert.equal(rankLabel("Q"), "O");
  assert.equal(rankLabel("10"), "B");
  assert.equal(cardName({ rank: "J", suit: "HEARTS" }), "Under of bells");
  assert.equal(cardName({ rank: "10", suit: "CLUBS" }), "Banner of roses");
  assert.equal(suitName("NO_TRUMPS"), "Obenabe");
  assert.equal(suitName("BOTTOM_UP"), "Undenufe");
  await loadLanguage("fr");
  await setLanguage("fr");
  assert.equal(cardName({ rank: "J", suit: "HEARTS" }), "Under de grelots");
  assert.equal(suitName("DIAMONDS"), "Écus");
  setDeck("SCHIEBER", "french");
  assert.equal(suitName("HEARTS"), "Cœur", "French faces keep the French words");
  assert.equal(suitName("NO_TRUMPS"), "Obenabe", "a Jass contract keeps its name");
});

test("a Swiss card shows its Swiss rank, and a 6 shows its 6", () => {
  setDeck("SCHIEBER", "swiss");
  let drawn = draw(PlayingCard, { card: { rank: "J", suit: "HEARTS" } });
  const face = drawn.target.querySelector("[data-card]");
  assert.equal(face?.getAttribute("aria-label"), "Under of bells");
  assert.ok(face?.textContent?.includes("U"), "the U is inside the accessible name");
  assert.ok(face?.classList.contains("swiss-bells"));
  drawn.done();
  drawn = draw(PlayingCard, { card: { rank: "6", suit: "SPADES" } });
  assert.equal(drawn.target.querySelector(".index.top b")?.textContent, "6");
  assert.equal(drawn.target.querySelector("[data-card]")?.getAttribute("aria-label"), "6 of acorns");
  drawn.done();
});

test("suit words in a text get their Swiss symbol", () => {
  setDeck("SCHIEBER", "swiss");
  assert.deepEqual(splitSuitText("Bells are trump", suitWordMap()), [{ suit: "hearts", word: "Bells" }, " are trump"]);
});

test("the face choice is kept on the device under its own key", () => {
  assert.equal(KEYS.cardFaces, "beelot.card-faces");
});
