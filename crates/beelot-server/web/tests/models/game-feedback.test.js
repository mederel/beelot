import { test } from "vitest";
import assert from "node:assert/strict";
import { FEEDBACK_COOLDOWN, countFeedbackMatch, emptyFeedback, funAnswer, loadFeedback, markAsked, reportUrl, saveFeedback, shouldAskFun } from "$lib/models/game-feedback";

const memoryStorage = () => {
  const data = new Map();
  return { getItem: (k) => data.get(k) ?? null, setItem: (k, v) => data.set(k, String(v)), removeItem: (k) => data.delete(k) };
};

test("the first finished match asks, a match is counted once", () => {
  let state = countFeedbackMatch(emptyFeedback(), "a");
  assert.equal(shouldAskFun(state), true);
  state = countFeedbackMatch(state, "a");
  assert.equal(state.matches, 1);
});

test("an answered or dismissed question stays away for the cooldown", () => {
  let state = markAsked(countFeedbackMatch(emptyFeedback(), "a"));
  assert.equal(shouldAskFun(state), false);
  for (let match = 1; match < FEEDBACK_COOLDOWN; match += 1) state = countFeedbackMatch(state, `m${match}`);
  assert.equal(shouldAskFun(state), false);
  state = countFeedbackMatch(state, "last");
  assert.equal(shouldAskFun(state), true);
});

test("the state survives a reload, and a corrupt or empty storage starts again", () => {
  const storage = memoryStorage();
  saveFeedback(storage, markAsked(countFeedbackMatch(emptyFeedback(), "a")));
  assert.deepEqual(loadFeedback(storage), { matches: 1, askedAt: 1, last: "a" });
  storage.setItem("beelot.feedback", "{nope");
  assert.deepEqual(loadFeedback(storage), emptyFeedback());
  assert.deepEqual(loadFeedback(memoryStorage()), emptyFeedback());
});

test("an answer carries the game and the language only", () => {
  assert.deepEqual(funAnswer(true, "CONTREE", "fr"), { fun: true, variant: "CONTREE", language: "fr" });
});

test("the report link holds the version, the screen's name and the language, never a table id", () => {
  const url = new URL(reportUrl({ repositoryUrl: "https://github.com/mederel/beelot/", version: "1.12.0", path: "/online/private/table/0123-abcd", language: "nl" }));
  assert.equal(url.origin + url.pathname, "https://github.com/mederel/beelot/issues/new");
  const body = url.searchParams.get("body");
  assert.match(body, /\*\*Version:\*\* 1\.12\.0/);
  assert.match(body, /\*\*Screen:\*\* table/);
  assert.match(body, /\*\*Language:\*\* nl/);
  assert.doesNotMatch(url.href, /0123-abcd/);
});

test("without an http(s) repository there is no link; a missing version reads unknown", () => {
  assert.equal(reportUrl({ repositoryUrl: undefined, version: "1", path: "/", language: "en" }), null);
  assert.equal(reportUrl({ repositoryUrl: "javascript:alert(1)", version: "1", path: "/", language: "en" }), null);
  assert.match(new URL(reportUrl({ repositoryUrl: "https://example.org/r", version: null, path: "/", language: "en" })).searchParams.get("body"), /unknown/);
});
