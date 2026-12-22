// The Daily hub's state (US-274): which card the viewer sees, and the variant's label.
import assert from "node:assert/strict";
import { test } from "vitest";
import { dailyStatus, dailyVariantKey, type DailyInfo } from "$lib/models/small";

const deal = (mine: DailyInfo["mine"], variant = "CLASSIC"): DailyInfo => ({ day: "2026-12-22", variant, rows: [], mine });

test("a guest is a guest, whatever the board says", () => {
  assert.equal(dailyStatus(deal(null), false), "guest");
});

test("a signed-in player who has not started can start the deal", () => {
  assert.equal(dailyStatus(deal(null), true), "ready");
});

test("a started attempt without a score is open", () => {
  assert.equal(dailyStatus(deal({ score: null }), true), "open");
});

test("a finished attempt is played", () => {
  assert.equal(dailyStatus(deal({ score: 42, rank: 2 }), true), "played");
});

test("the variant's label follows the day's variant", () => {
  assert.equal(dailyVariantKey(deal(null, "CLASSIC")), "Classic Belote");
  assert.equal(dailyVariantKey(deal(null, "CONTREE")), "Contrée");
  assert.equal(dailyVariantKey(deal(null, "BELA")), "Bela");
  assert.equal(dailyVariantKey(deal(null, "BULGARIAN")), "Bulgarian Belot");
});
