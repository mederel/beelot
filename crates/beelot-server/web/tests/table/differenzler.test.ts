// Differenzler's own parts of the table (US-222): the prediction panel, the scores in the header and the results.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { test, vi } from "vitest";
import { differenzlerRows } from "$lib/models/differenzler";
import { loadLanguage, setLanguage, suitName } from "$lib/i18n/i18n.svelte";
import { playView } from "$lib/models/game-events";
import DifferenzlerResult from "../../src/table/DifferenzlerResult.svelte";
import DifferenzlerScores from "../../src/table/DifferenzlerScores.svelte";
import PredictionPanel from "../../src/table/PredictionPanel.svelte";
import { snapshot } from "../support/differenzler";

function render(component: any, props: Record<string, unknown>) {
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(component, { target, props });
  flushSync();
  return { target, done: () => unmount(app) };
}

const texts = (root: ParentNode, selector: string) => [...root.querySelectorAll(selector)].map((item) => item.textContent?.replace(/\s+/g, " ").trim());

test("the panel steps by 1 and 10 within the bounds and sends the prediction", () => {
  const sent: number[] = [];
  const { target, done } = render(PredictionPanel, { disabled: false, onpredict: (points: number) => sent.push(points) });
  const field = target.querySelector<HTMLInputElement>("input")!;
  const press = (step: string) => {
    target.querySelector<HTMLButtonElement>(`[data-step="${step}"]`)!.click();
    flushSync();
  };
  const confirm = () => target.querySelector<HTMLButtonElement>("[data-predict]")!;
  assert.equal(field.value, "");
  assert.equal(confirm().disabled, true);
  press("10");
  press("10");
  press("1");
  assert.equal(field.value, "21");
  press("-10");
  press("-1");
  assert.equal(field.value, "10");
  press("-10");
  press("-10");
  assert.equal(field.value, "0");
  confirm().click();
  for (const typed of ["158", "1.5", "-1", ""]) {
    field.value = typed;
    field.dispatchEvent(new Event("input"));
    flushSync();
    assert.equal(confirm().disabled, true, typed);
  }
  field.value = "157";
  field.dispatchEvent(new Event("input"));
  flushSync();
  press("10");
  assert.equal(field.value, "157");
  confirm().click();
  assert.deepEqual(sent, [0, 157]);
  done();
});

test("the signed numbers and the range read left to right in a right-to-left language", () => {
  const { target, done } = render(PredictionPanel, { disabled: false, onpredict: () => {} });
  for (const control of target.querySelectorAll("[data-step], input")) assert.equal(control.getAttribute("dir"), "ltr");
  done();
});

test("the header gives each player's points against the prediction and the total, and the deal", () => {
  const rows = differenzlerRows(snapshot({ taken: [12, 0, 30] }))!;
  const { target, done } = render(DifferenzlerScores, { rows, deal: 3, deals: 12 });
  assert.match(target.textContent!, /Deal 3 of 12/);
  assert.deepEqual(texts(target, "[data-player] [data-taken]"), ["12 / 40", "0 / 60", "30 / 50"]);
  assert.deepEqual(texts(target, "[data-player] [data-total]"), ["5", "9", "2"]);
  assert.equal(target.querySelector("[data-player].mine [data-name]")?.textContent?.trim(), "You");
  done();
});

test("the header names the trump once the cards are dealt, from the board's name or the card's suit", () => {
  const rows = differenzlerRows(snapshot({}))!;
  for (const trump of ["Hearts", "HEARTS"]) {
    const { target, done } = render(DifferenzlerScores, { rows, deal: 3, deals: 12, trump });
    assert.equal(texts(target, ".deal")[0], `Deal 3 of 12 · ${suitName("HEARTS")}`);
    assert.ok(target.querySelector(".deal .suit"), "the suit is drawn");
    done();
  }
});

test("a deal's result lists each prediction, points, penalty and total", () => {
  const rows = differenzlerRows(snapshot({ taken: [41, 44, 72], over: true }))!;
  const { target, done } = render(DifferenzlerResult, { rows });
  const cells = [...target.querySelectorAll("tbody tr")].map((row) => texts(row, "th, td"));
  assert.deepEqual(cells[0], ["You", "40", "41", "1", "5"]);
  assert.deepEqual(cells[2], ["Luc", "50", "72", "22", "2"]);
  done();
});

test("the final result lists the players from first to last with their totals", () => {
  const rows = differenzlerRows(snapshot({ places: [2, 3, 1], complete: true, over: true }))!;
  const { target, done } = render(DifferenzlerResult, { rows, final: true });
  const cells = [...target.querySelectorAll("tbody tr")].map((row) => texts(row, "th, td"));
  assert.deepEqual(cells, [
    ["1", "Luc", "2"],
    ["2", "You", "5"],
    ["3", "Camille", "9"]
  ]);
  done();
});

test("a deal's end is announced without a contract", () => {
  const board = { seats: [{ name: "You" }], activePlayerIndex: 0, currentTrick: [], completedTricks: 12, reviewingCompletedTrick: false, roundResult: {}, variant: "DIFFERENZLER" };
  const view = playView(board as never, { complete: false } as never);
  assert.deepEqual(view.kind === "play" && view.round, { made: null });
});

test("an Arabic player of the Mashreq reads the scores in their digits", async () => {
  vi.stubGlobal("navigator", { language: "ar-EG", languages: ["ar-EG"] });
  await loadLanguage("ar");
  await setLanguage("ar");
  const rows = differenzlerRows(snapshot({ taken: [12, 0, 30] }))!;
  const header = render(DifferenzlerScores, { rows, deal: 3, deals: 12 });
  assert.deepEqual(texts(header.target, "[data-player] [data-taken]"), ["١٢ / ٤٠", "٠ / ٦٠", "٣٠ / ٥٠"]);
  header.done();
  const result = render(DifferenzlerResult, { rows });
  assert.deepEqual(texts(result.target, "tbody tr:first-child td").slice(0, 2), ["٤٠", "١٢"]);
  result.done();
  await setLanguage("en");
  vi.unstubAllGlobals();
});
