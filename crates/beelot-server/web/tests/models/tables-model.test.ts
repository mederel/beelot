// US-273: the small rules of the Tables page — the address of a panel, the minutes of a leaver wait and the
// shape of an invitation code.
import assert from "node:assert/strict";
import { test } from "vitest";
import { leaverWaitMinutes, panelPath, validJoinCode } from "$lib/features/tables/tables-model";

test("each panel has its own address, and Find game is the default", () => {
  assert.equal(panelPath("find"), "/tables");
  assert.equal(panelPath("private"), "/tables?panel=private");
  assert.equal(panelPath("friends"), "/tables?panel=friends");
});

test("the leaver wait reads its minutes from the failed request's body", () => {
  assert.equal(leaverWaitMinutes({ code: "leaver-wait", params: { minutes: 5 } }), 5);
  assert.equal(leaverWaitMinutes({ code: "table-closed" }), null);
  assert.equal(leaverWaitMinutes({ code: "leaver-wait", params: { minutes: 0 } }), null);
  assert.equal(leaverWaitMinutes({ code: "leaver-wait", params: { minutes: "5" } }), 5);
  assert.equal(leaverWaitMinutes({ code: "leaver-wait" }), null);
  assert.equal(leaverWaitMinutes(null), null);
  assert.equal(leaverWaitMinutes({}), null);
});

test("an invitation code is six letters and digits", () => {
  assert.equal(validJoinCode("ABC234"), true);
  assert.equal(validJoinCode("abc234"), true);
  assert.equal(validJoinCode("AB"), false);
  assert.equal(validJoinCode(""), false);
  assert.equal(validJoinCode("ABC-234"), true);
});
