// The choosing panel of Schieber (US-220): the four suits, Obenabe and Undenufe, each with its multiplier when the table
// plays them, and Schieben for forehand only.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { test } from "vitest";
import { auctionSheet } from "$lib/models/auction-sheet";
import ChoosingPanel from "../../src/table/ChoosingPanel.svelte";

function panel(pushed: boolean, multipliers: boolean) {
  const model = auctionSheet(
    { variant: "SCHIEBER", round: 1, playerTurn: true, complete: false, activePlayer: "You", highestBid: 0, coincheAllowed: false, pushed },
    { multipliers }
  );
  const chosen: string[] = [];
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(ChoosingPanel, { target, props: { model, disabled: false, onchoose: (trump: string) => chosen.push(trump), onschieben: () => chosen.push("schieben") } });
  flushSync();
  return { target, chosen, done: () => unmount(app) };
}

test("forehand sees Schieben and the six modes with their multipliers", () => {
  const { target, chosen, done } = panel(false, true);
  const buttons = [...target.querySelectorAll("button")];
  assert.equal(buttons.length, 7);
  const schieben = buttons.find((button) => button.dataset.choice === "schieben");
  assert.ok(schieben);
  assert.deepEqual(
    [...target.querySelectorAll("[data-multiplier]")].map((badge) => badge.textContent?.trim()),
    ["×1", "×1", "×2", "×2", "×3", "×4"]
  );
  buttons.find((button) => button.dataset.choice === "BOTTOM_UP")?.click();
  schieben?.click();
  assert.deepEqual(chosen, ["BOTTOM_UP", "schieben"]);
  done();
});

test("the partner the choice was pushed to has no Schieben, and no multiplier shows when they are off", () => {
  const { target, done } = panel(true, false);
  assert.equal(target.querySelector('[data-choice="schieben"]'), null);
  assert.equal(target.querySelectorAll("[data-multiplier]").length, 0);
  assert.equal(target.querySelectorAll("button").length, 6);
  done();
});
