// The state of a card and the rule of the turn (US-270).
import assert from "node:assert/strict";
import { test } from "vitest";
import type { IllegalCard } from "$lib/api/types";
import { cardState, playRule } from "$lib/models/card-affordance";

const card = (rank: string, suit: string) => ({ rank, suit }) as IllegalCard["card"];
const follow = (rank: string): IllegalCard => ({ card: card(rank, "CLUBS"), reason: "MUST_FOLLOW", suit: "HEARTS" });

test("a legal card of a live hand is legal, a refused one is illegal, every card of a hand that is not live is idle", () => {
  const illegal = { "8-CLUBS": follow("8") };
  assert.equal(cardState("A-HEARTS", { live: true, legal: ["A-HEARTS"], illegal }), "legal");
  assert.equal(cardState("8-CLUBS", { live: true, legal: ["A-HEARTS"], illegal }), "illegal");
  assert.equal(cardState("A-HEARTS", { live: false, legal: ["A-HEARTS"], illegal }), "idle");
  assert.equal(cardState("8-CLUBS", { live: false, legal: ["A-HEARTS"], illegal }), "idle");
});

test("a card that is neither legal nor refused is idle", () => {
  assert.equal(cardState("7-SPADES", { live: true, legal: ["A-HEARTS"], illegal: {} }), "idle");
});

test("the rule of a turn is the reason the server gives for the cards it refuses", () => {
  assert.deepEqual(playRule({ legal: ["A-HEARTS"], illegal: { "8-CLUBS": follow("8") }, trump: "SPADES" }), { key: "Follow the suit led: {0}", suit: "HEARTS" });
  assert.deepEqual(playRule({ legal: ["J-SPADES"], illegal: { "8-CLUBS": { card: card("8", "CLUBS"), reason: "MUST_TRUMP" } }, trump: "SPADES" }), {
    key: "You must trump.",
    suit: null
  });
  assert.deepEqual(playRule({ legal: ["A-SPADES"], illegal: { "8-SPADES": { card: card("8", "SPADES"), reason: "MUST_OVERTRUMP" } }, trump: "SPADES" }), {
    key: "Play a higher trump.",
    suit: null
  });
  assert.deepEqual(playRule({ legal: ["A-SPADES"], illegal: { "8-SPADES": { card: card("8", "SPADES"), reason: "MUST_OVERTRUMP" } }, trump: "ALL_TRUMPS" }), {
    key: "Play a higher card.",
    suit: null
  });
});

test("when no card is refused, any card may be played; with nothing to play there is no rule", () => {
  assert.deepEqual(playRule({ legal: ["A-HEARTS", "8-CLUBS"], illegal: {}, trump: "SPADES" }), { key: "Play any card.", suit: null });
  assert.equal(playRule({ legal: [], illegal: {}, trump: "SPADES" }), null);
});
