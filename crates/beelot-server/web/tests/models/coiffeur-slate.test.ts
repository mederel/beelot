// Coiffeur (US-221): the ten cells and what each plays, the choosing sheet and the slate's rows.
import assert from "node:assert/strict";
import { test } from "vitest";
import { auctionSheet } from "$lib/models/auction-sheet";
import { COIFFEUR_CELLS, coiffeurPlayCode, coiffeurPlays } from "$lib/models/coiffeur";
import { slateRows } from "$lib/models/coiffeur-slate";

test("the ten cells come in slate order, multiplying by one to ten", () => {
  assert.deepEqual(
    COIFFEUR_CELLS.map(({ cell, multiplier }) => [cell, multiplier]),
    [
      ["SPADES", 1],
      ["CLUBS", 2],
      ["DIAMONDS", 3],
      ["HEARTS", 4],
      ["OBENABE", 5],
      ["UNDENUFE", 6],
      ["SLALOM", 7],
      ["GUSTAV", 8],
      ["JOKER1", 9],
      ["JOKER2", 10]
    ]
  );
});

test("a suit, Obenabe and Undenufe play themselves; Slalom and Gustav ask the start; a joker any of the eight others", () => {
  assert.deepEqual(coiffeurPlays("DIAMONDS"), [{ kind: "SUIT", suit: "DIAMONDS" }]);
  assert.deepEqual(coiffeurPlays("UNDENUFE"), [{ kind: "UNDENUFE" }]);
  assert.deepEqual(coiffeurPlays("SLALOM"), [
    { kind: "SLALOM", first: "TOP_DOWN" },
    { kind: "SLALOM", first: "BOTTOM_UP" }
  ]);
  assert.deepEqual(coiffeurPlays("GUSTAV").map(coiffeurPlayCode), ["GUSTAV_TOP_DOWN", "GUSTAV_BOTTOM_UP"]);
  assert.deepEqual(coiffeurPlays("JOKER2").map(coiffeurPlayCode), [
    "SPADES",
    "CLUBS",
    "DIAMONDS",
    "HEARTS",
    "OBENABE",
    "UNDENUFE",
    "SLALOM_TOP_DOWN",
    "SLALOM_BOTTOM_UP",
    "GUSTAV_TOP_DOWN",
    "GUSTAV_BOTTOM_UP"
  ]);
});

const bidding = { variant: "COIFFEUR" as const, round: 1, playerTurn: true, complete: false, activePlayer: "You", highestBid: 0, coincheAllowed: false };

test("the chooser sees the ten cells, the filled ones disabled, and Schieben as forehand", () => {
  const sheet = auctionSheet({ ...bidding, coiffeurOpen: ["CLUBS", "SLALOM", "JOKER1"] });
  assert.equal(sheet.mode, "coiffeur");
  assert.equal(sheet.title, "Choose a contract of your slate or push");
  assert.deepEqual(
    sheet.coiffeur?.map(({ cell, multiplier, disabled }) => [cell, multiplier, disabled]),
    [
      ["SPADES", 1, true],
      ["CLUBS", 2, false],
      ["DIAMONDS", 3, true],
      ["HEARTS", 4, true],
      ["OBENABE", 5, true],
      ["UNDENUFE", 6, true],
      ["SLALOM", 7, false],
      ["GUSTAV", 8, true],
      ["JOKER1", 9, false],
      ["JOKER2", 10, true]
    ]
  );
  assert.ok(sheet.coiffeur?.find(({ cell }) => cell === "SPADES")?.filled);
  assert.deepEqual(sheet.schieben, { shown: true, disabled: false });
});

test("the partner pushed to must choose, and nobody chooses out of turn", () => {
  const pushed = auctionSheet({ ...bidding, pushed: true, coiffeurOpen: ["CLUBS"] });
  assert.equal(pushed.schieben.shown, false);
  assert.equal(pushed.title, "Your partner pushed: choose a contract");
  const waiting = auctionSheet({ ...bidding, playerTurn: false, activePlayer: "Chloe", coiffeurOpen: ["CLUBS"] });
  assert.ok(waiting.coiffeur?.every(({ disabled }) => disabled));
  assert.equal(waiting.schieben.disabled, true);
});

test("the slate's rows hold each team's score or nothing, and mark the cell just filled", () => {
  const cells: (number | null)[][] = [Array(10).fill(null), Array(10).fill(null)];
  cells[0][6] = 1099;
  cells[1][0] = 0;
  cells[1][9] = 2570;
  const rows = slateRows({ cells: cells as [(number | null)[], (number | null)[]], totals: [1099, 2570], deals: 3, ofDeals: 20 }, { team: 1, cell: "JOKER2" });
  assert.equal(rows.length, 10);
  assert.deepEqual(rows[6], { cell: "SLALOM", multiplier: 7, scores: [1099, null], just: null });
  assert.deepEqual(rows[0].scores, [null, 0]);
  assert.deepEqual(rows[9], { cell: "JOKER2", multiplier: 10, scores: [null, 2570], just: 1 });
  assert.ok(slateRows({ cells: cells as [(number | null)[], (number | null)[]], totals: [0, 0], deals: 0, ofDeals: 20 }, null).every((row) => row.just === null));
});

test("the cell the last deal filled is the chooser's team's, read from the board", async () => {
  const { lastFilled } = await import("$lib/models/coiffeur-slate");
  const roundResult = { coiffeur: { cell: "GUSTAV", play: { kind: "GUSTAV", first: "TOP_DOWN" } } };
  assert.deepEqual(lastFilled({ declaringTeam: "East–West", roundResult } as never), { team: 1, cell: "GUSTAV" });
  assert.deepEqual(lastFilled({ declaringTeam: "North–South", roundResult } as never), { team: 0, cell: "GUSTAV" });
  assert.equal(lastFilled({ declaringTeam: "North–South", roundResult: null } as never), null);
  assert.equal(lastFilled(null), null);
});
