import assert from "node:assert/strict";
import { test } from "vitest";
import { CROSSFADE_SECONDS, crossfadeStartMs, nextIndex, parseSets, trackFor } from "$lib/audio/music-set";

const sets = [{ key: "comic-night", theme: "comic", mode: "night" as const, tracks: ["audio/comic-night/01.mp3", "audio/comic-night/02.mp3"] }];

test("a manifest with a set of tracks is read; anything else gives no sets", () => {
  assert.equal(parseSets(sets).length, 1);
  assert.deepEqual(parseSets(null), []);
  assert.deepEqual(parseSets({ key: "x" }), []);
  assert.deepEqual(parseSets([{ key: "x", theme: "comic", mode: "dusk", tracks: ["a"] }]), []);
  assert.deepEqual(parseSets([{ key: "x", theme: "comic", mode: "day", tracks: [] }]), []);
  assert.deepEqual(parseSets([{ key: "x", theme: "comic", mode: "day", tracks: [3] }]), []);
});

test("a set plays its tracks in order and loops back to the first", () => {
  assert.equal(trackFor(sets, "comic-night", "comic", 0), "audio/comic-night/01.mp3");
  assert.equal(trackFor(sets, "comic-night", "comic", 1), "audio/comic-night/02.mp3");
  assert.equal(trackFor(sets, "comic-night", "comic", 2), "audio/comic-night/01.mp3");
  assert.equal(nextIndex(1, 2), 0);
  assert.equal(nextIndex(0, 0), 0);
});

test("a missing set plays the theme's loop, so nothing goes silent", () => {
  assert.equal(trackFor([], "ruby-day", "ruby", 0), "/music/ruby.ogg");
});

test("the crossfade starts seven seconds before the end of a track", () => {
  assert.equal(CROSSFADE_SECONDS, 7);
  assert.equal(crossfadeStartMs(190), 183000);
  assert.equal(crossfadeStartMs(5), 0);
  assert.equal(crossfadeStartMs(Number.NaN), 0);
});
