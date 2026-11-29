// Differenzler (US-222): the prediction a player may send, the rows of the scores, and what the other models show when
// everyone plays for themselves.
import assert from "node:assert/strict";
import { test } from "vitest";
import { auctionSheet } from "$lib/models/auction-sheet";
import { contractFromBoard } from "$lib/models/contract-badge";
import { differenzlerRows, individualRecent, rankedRows, stepPrediction, validPrediction } from "$lib/models/differenzler";
import { onlineResumeCard, resumeCard } from "$lib/models/home-status";
import { lobbyModel } from "$lib/models/lobby-model";
import { individualMatchEnd } from "$lib/models/moments";
import { seatCountOf } from "$lib/models/seat-count";
import { createRequest, DEFAULT_SETUP, loadSetup, setupBlocks, targetsOf, VARIANTS } from "$lib/models/setup-form";
import { tableStatus } from "$lib/models/table-status";
import { placementOf } from "../../src/table/game.svelte";
import { memoryStore, snapshot } from "../support/differenzler";

test("a prediction is a whole number from 0 to 157", () => {
  for (const text of ["", " ", "-1", "1.5", "158", "1000", "12a", "1e2"]) assert.equal(validPrediction(text), null, text);
  assert.equal(validPrediction("0"), 0);
  assert.equal(validPrediction("157"), 157);
  assert.equal(validPrediction(" 40 "), 40);
});

test("a prediction may be typed with Arabic-Indic digits, as an Arabic keyboard writes them", () => {
  assert.equal(validPrediction("١٥٧"), 157);
  assert.equal(validPrediction("٠"), 0);
  assert.equal(validPrediction("١٥٨"), null);
  assert.equal(stepPrediction("٤٠", 10), 50);
});

test("a step stays within the bounds, and starts from 0 when nothing is typed", () => {
  assert.equal(stepPrediction("", 10), 10);
  assert.equal(stepPrediction("", -1), 0);
  assert.equal(stepPrediction("5", -10), 0);
  assert.equal(stepPrediction("150", 10), 157);
  assert.equal(stepPrediction("40", 1), 41);
});

test("the rows give each seat its prediction and total, and its penalty once the deal is over", () => {
  const playing = differenzlerRows(snapshot({ taken: [12, 0, 30] }))!;
  assert.deepEqual(
    playing.map((row) => [row.name, row.prediction, row.taken, row.penalty, row.total, row.mine]),
    [
      ["You", 40, 12, null, 5, true],
      ["Camille", 60, 0, null, 9, false],
      ["Luc", 50, 30, null, 2, false]
    ]
  );
  const over = differenzlerRows(snapshot({ taken: [41, 44, 72], over: true }))!;
  assert.deepEqual(
    over.map((row) => row.penalty),
    [1, 16, 22]
  );
  assert.equal(differenzlerRows({ table: { seats: [] } } as never), null);
});

test("the ranking orders the rows by place", () => {
  const rows = differenzlerRows(snapshot({ places: [2, 3, 1] }))!;
  assert.deepEqual(
    rankedRows(rows).map((row) => row.name),
    ["Luc", "You", "Camille"]
  );
});

test("the match end ranks the players and says whether the viewer came first", () => {
  const seen = snapshot({ places: [2, 3, 1], complete: true, over: true });
  const model = individualMatchEnd(seen.match, differenzlerRows(seen)!)!;
  assert.equal(model.winner, "Luc");
  assert.equal(model.iWon, false);
  assert.deepEqual(
    model.ranking?.map((row) => row.place),
    [1, 2, 3]
  );
  assert.deepEqual(model.podium, []);
  const first = snapshot({ places: [1, 3, 2], complete: true, over: true });
  assert.equal(individualMatchEnd(first.match, differenzlerRows(first)!)!.iWon, true);
  assert.equal(individualMatchEnd(snapshot({}).match, differenzlerRows(snapshot({}))!), null);
});

test("three seats sit at the bottom, left and right", () => {
  assert.equal(seatCountOf("DIFFERENZLER", 3), 3);
  assert.equal(seatCountOf("DIFFERENZLER"), 4);
  assert.equal(seatCountOf("CLASSIC", 3), 4);
  assert.deepEqual(
    [1, 2, 0].map((seat) => placementOf(seat, 1, 3)),
    ["bottom", "left", "right"]
  );
});

test("the setup asks the players and no target or announcements, and names as many seats", () => {
  assert.ok(VARIANTS.includes("DIFFERENZLER"));
  assert.deepEqual(targetsOf("DIFFERENZLER"), []);
  const blocks = setupBlocks("solo", "DIFFERENZLER");
  assert.deepEqual([blocks.players, blocks.target, blocks.announcements], [true, false, false]);
  assert.equal(setupBlocks("solo", "CLASSIC").players, false);
  assert.equal(setupBlocks("crew", "DIFFERENZLER").players, false);
  const values = { ...DEFAULT_SETUP, variant: "DIFFERENZLER" as const, players: 3 as const, seats: ["Ana", "Ben", "Cleo", "Dan"], playerName: "" };
  const request = createRequest("pass", values);
  assert.equal(request.differenzlerPlayers, 3);
  assert.equal("target" in request, false);
  assert.deepEqual(request.seats, ["Ana", "Ben", "Cleo"]);
  assert.equal("differenzlerPlayers" in createRequest("solo", { ...values, variant: "CLASSIC" }), false);
  const stored = JSON.stringify({ variant: "DIFFERENZLER", difficulty: "RELAXED", announcements: true, allTrumps: false, target: 0, players: 3 });
  assert.equal(loadSetup(memoryStore({ "beelot.setup.solo": stored }), "solo").players, 3);
  const older = JSON.stringify({ variant: "CLASSIC", difficulty: "RELAXED", announcements: true, allTrumps: false, target: 1000 });
  assert.equal(loadSetup(memoryStore({ "beelot.setup.solo": older }), "solo").players, 4);
});

test("the lobby seats three without teams, a target or announcements", () => {
  const table = { ...snapshot({}).table, status: "WAITING_FOR_PLAYERS", differenzlerPlayers: 3 } as const;
  const model = lobbyModel(table);
  assert.equal(model.seats.length, 3);
  assert.deepEqual(
    model.seats.map((seat) => seat.team),
    [null, null, null]
  );
  assert.equal(model.summary.players, 3);
  assert.equal(model.summary.target, null);
  assert.equal(model.summary.announcementsShown, false);
  assert.equal(lobbyModel({ ...table, variant: "CLASSIC" }).summary.players, null);
});

test("home's resume card shows the viewer's penalties and the deal, no teams", () => {
  const solo = resumeCard(snapshot({}))!;
  assert.deepEqual(solo.individual, { total: 5, deal: 3, of: 12 });
  const online = onlineResumeCard({ ...snapshot({}), kind: "PRIVATE", you: 2, table: { ...snapshot({}).table, kind: "PRIVATE" } })!;
  assert.equal(online.individual?.total, 2);
});

test("nobody contracts, the sheet only asks a prediction, and the status says so", () => {
  const board = { declaringPlayerIndex: 0, seats: [{ name: "You" }], variant: "DIFFERENZLER", contractValue: 0, trump: "HEARTS", coinched: false };
  assert.equal(contractFromBoard(board as never), null);
  const sheet = auctionSheet({ variant: "DIFFERENZLER", round: 1, playerTurn: true, complete: false, activePlayer: "You", highestBid: 0, coincheAllowed: false });
  assert.equal(sheet.mode, "predict");
  assert.deepEqual([sheet.suits, sheet.values, sheet.take, sheet.bid], [[], null, null, null]);
  assert.deepEqual(tableStatus({ phase: "bidding", predicting: true, myTurn: true, activeName: "You", passAndPlay: false }), { text: "Your turn to predict", args: [] });
  assert.deepEqual(tableStatus({ phase: "bidding", predicting: true, myTurn: true, activeName: "Ana", passAndPlay: true }), { text: "{0}, your turn to predict", args: ["Ana"] });
});

test("a finished match in the history shows the place, the viewer's total and the others' totals, no team", () => {
  const players = [
    { name: "Camille", score: 90, place: 3 },
    { name: "Ana", score: 41, place: 2 },
    { name: "Luc", score: 12, place: 1 }
  ];
  assert.deepEqual(individualRecent({ place: 2, teamScore: 41, players }), {
    place: 2,
    total: 41,
    others: [
      { name: "Luc", score: 12 },
      { name: "Camille", score: 90 }
    ]
  });
  assert.equal(individualRecent({ teamScore: 1000 }), null);
});
