// Coiffeur's choosing panel (US-221): the ten cells of the slate with their multipliers, the filled ones disabled; a
// cell with one play is chosen at once, Slalom and Gustav ask their start, a joker the contract it plays; Schieben for
// forehand only.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { test } from "vitest";
import type { CoiffeurCell, CoiffeurChoice } from "$lib/api/types";
import { auctionSheet } from "$lib/models/auction-sheet";
import CoiffeurPanel from "../../src/table/CoiffeurPanel.svelte";

function panel(open: CoiffeurCell[], pushed = false) {
  const model = auctionSheet({
    variant: "COIFFEUR",
    round: 1,
    playerTurn: true,
    complete: false,
    activePlayer: "You",
    highestBid: 0,
    coincheAllowed: false,
    pushed,
    coiffeurOpen: open
  });
  const chosen: (CoiffeurChoice | "schieben")[] = [];
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(CoiffeurPanel, {
    target,
    props: { model, disabled: false, onchoose: (choice: CoiffeurChoice) => chosen.push(choice), onschieben: () => chosen.push("schieben") }
  });
  flushSync();
  const button = (choice: string) => target.querySelector<HTMLButtonElement>(`[data-choice="${choice}"]`);
  return { target, chosen, button, done: () => unmount(app) };
}

test("forehand sees the ten cells with their multipliers, the filled ones disabled, and Schieben", () => {
  const { target, chosen, button, done } = panel(["CLUBS", "SLALOM", "JOKER1"]);
  assert.deepEqual(
    [...target.querySelectorAll("[data-multiplier]")].map((badge) => badge.textContent?.trim()),
    ["×1", "×2", "×3", "×4", "×5", "×6", "×7", "×8", "×9", "×10"]
  );
  assert.equal(button("SPADES")?.disabled, true);
  assert.equal(button("CLUBS")?.disabled, false);
  button("CLUBS")?.click();
  button("schieben")?.click();
  assert.deepEqual(chosen, [{ cell: "CLUBS", play: { kind: "SUIT", suit: "CLUBS" } }, "schieben"]);
  done();
});

test("Slalom asks which order it starts with, and the step can be left", () => {
  const { chosen, button, done } = panel(["SLALOM"]);
  button("SLALOM")?.click();
  flushSync();
  assert.equal(button("SPADES"), null, "the second step replaces the cells");
  assert.ok(button("SLALOM_TOP_DOWN"));
  button("back")?.click();
  flushSync();
  assert.ok(button("SPADES"));
  button("SLALOM")?.click();
  flushSync();
  button("SLALOM_BOTTOM_UP")?.click();
  assert.deepEqual(chosen, [{ cell: "SLALOM", play: { kind: "SLALOM", first: "BOTTOM_UP" } }]);
  done();
});

test("a joker asks the contract it plays, among the eight others with their starts", () => {
  const { target, chosen, button, done } = panel(["JOKER2"], true);
  assert.equal(button("schieben"), null, "the partner pushed to may not push back");
  button("JOKER2")?.click();
  flushSync();
  assert.equal(target.querySelectorAll("[data-play]").length, 10);
  button("GUSTAV_TOP_DOWN")?.click();
  assert.deepEqual(chosen, [{ cell: "JOKER2", play: { kind: "GUSTAV", first: "TOP_DOWN" } }]);
  done();
});
