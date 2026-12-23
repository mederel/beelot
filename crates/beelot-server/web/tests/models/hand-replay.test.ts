import assert from "node:assert/strict";
import { test } from "vitest";
import { cardText, parseCard, stepCount, stepOf, trickExplanation, type SharedHand } from "$lib/models/hand-replay";
import { handLinkUrl } from "$lib/models/small";
import { routeFor } from "$lib/models/routes";

// Two tricks of four seats are enough to step through: seat 0 leads both.
const hand: SharedHand = {
  trump: "SPADES",
  declarer: 0,
  points: { northSouth: 80, eastWest: 82 },
  tricks: [
    {
      winner: 1,
      cards: [
        { seat: 0, card: "7H" },
        { seat: 1, card: "AH" },
        { seat: 2, card: "8H" },
        { seat: 3, card: "9H" }
      ]
    },
    {
      winner: 0,
      cards: [
        { seat: 1, card: "10S" },
        { seat: 2, card: "7S" },
        { seat: 3, card: "8S" },
        { seat: 0, card: "JS" }
      ]
    }
  ]
};

test("a card's text is its rank then its suit's initial", () => {
  assert.deepEqual(parseCard("10S"), { rank: "10", suit: "SPADES" });
  assert.equal(cardText(parseCard("JH")), "JH");
});

test("the deal shows every hand and the seat that leads", () => {
  const dealt = stepOf(hand, 0);
  assert.deepEqual(
    dealt.hands.map((cards) => cards.length),
    [2, 2, 2, 2]
  );
  assert.equal(dealt.trickNumber, 0);
  assert.equal(dealt.next, 0);
  assert.deepEqual(dealt.place, { trick: 0, position: 0 });
});

test("each card played leaves its hand and joins the trick", () => {
  const two = stepOf(hand, 2);
  assert.deepEqual(
    two.hands.map((cards) => cards.length),
    [1, 1, 2, 2]
  );
  assert.deepEqual(
    two.trick.map((entry) => entry.seat),
    [0, 1]
  );
  assert.equal(two.next, 2);
});

test("a complete trick stays until the next card, and the place is the next trick's", () => {
  const four = stepOf(hand, 4);
  assert.equal(four.trick.length, 4);
  assert.equal(four.trickNumber, 1);
  assert.deepEqual(four.place, { trick: 1, position: 0 });
  assert.equal(four.next, 1);
});

test("at the end nobody plays", () => {
  const end = stepOf(hand, stepCount(hand));
  assert.equal(end.next, null);
  assert.equal(end.place, null);
  assert.equal(end.trickNumber, 2);
  assert.ok(end.hands.every((cards) => cards.length === 0));
});

test("a hand's link opens the hand view with its token", () => {
  assert.equal(handLinkUrl("https://beelot.example", "abc"), "https://beelot.example/hand/abc");
  assert.deepEqual(routeFor("/hand/abc"), { view: "hand", tab: null, sheet: null, phase: null, params: { id: "abc" } });
});

test("a finished trick says who led it and who won it; the deal and unknown tricks say nothing (US-272)", () => {
  assert.deepEqual(trickExplanation(hand, 1), { leader: 0, winner: 1 });
  assert.deepEqual(trickExplanation(hand, 2), { leader: 1, winner: 0 });
  assert.equal(trickExplanation(hand, 0), null);
  assert.equal(trickExplanation(hand, 3), null);
});

test("a two-seat round steps through its own trick size (US-276)", () => {
  const two: SharedHand = {
    trump: "HEARTS",
    declarer: 0,
    players: 2,
    tricks: [
      {
        winner: 1,
        cards: [
          { seat: 0, card: "7H" },
          { seat: 1, card: "AH" }
        ]
      },
      {
        winner: 1,
        cards: [
          { seat: 1, card: "10S" },
          { seat: 0, card: "7S" }
        ]
      }
    ]
  };
  assert.equal(stepCount(two), 4);
  assert.equal(stepOf(two, 0).hands.length, 2);
  assert.equal(stepOf(two, 2).trick.length, 2);
  assert.equal(stepOf(two, 3).trickNumber, 2);
  assert.equal(stepOf(two, 4).next, null);
});

test("a three-seat round holds three hands (US-276)", () => {
  const three: SharedHand = {
    trump: "HEARTS",
    declarer: 0,
    players: 3,
    tricks: [
      {
        winner: 2,
        cards: [
          { seat: 0, card: "6H" },
          { seat: 1, card: "7H" },
          { seat: 2, card: "JH" }
        ]
      }
    ]
  };
  assert.equal(stepCount(three), 3);
  assert.equal(stepOf(three, 0).hands.length, 3);
});
