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
  assert.equal(trackFor(sets, "comic-night", "comic", 0), "/music/audio/comic-night/01.mp3");
  assert.equal(trackFor(sets, "comic-night", "comic", 1), "/music/audio/comic-night/02.mp3");
  assert.equal(trackFor(sets, "comic-night", "comic", 2), "/music/audio/comic-night/01.mp3");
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

import { createSetPlayer, shuffledOrder, type MusicSet, type SetAudio } from "$lib/audio/music-set";

const fullSets: MusicSet[] = [{ key: "comic-night", theme: "comic", mode: "night", tracks: ["a.mp3", "b.mp3", "c.mp3"] }];

function fakeAudio(): SetAudio & { plays: number } {
  return {
    src: "",
    volume: 0,
    paused: true,
    currentTime: 0,
    duration: 190,
    plays: 0,
    play() {
      this.plays += 1;
      this.paused = false;
    },
    pause() {
      this.paused = true;
    }
  } as SetAudio & { plays: number };
}

function rig() {
  const audios = [fakeAudio(), fakeAudio()] as [SetAudio & { plays: number }, SetAudio & { plays: number }];
  const queue: (() => void)[] = [];
  const player = createSetPlayer(
    audios,
    (callback) => queue.push(callback),
    () => 0
  );
  const run = (n: number) => {
    for (let i = 0; i < n && queue.length; i += 1) queue.shift()!();
  };
  return { audios, player, run };
}

test("the order starts with the first track and then holds each track once", () => {
  assert.equal(shuffledOrder(7, () => 0.5)[0], 0);
  const order = shuffledOrder(7);
  assert.deepEqual(
    [...order].sort((x, y) => x - y),
    [0, 1, 2, 3, 4, 5, 6]
  );
  assert.deepEqual(shuffledOrder(0), []);
});

test("an unknown set is refused, so the caller plays the loop", () => {
  const { player } = rig();
  assert.equal(player.update({ want: true, key: "ruby-day", sets: fullSets, gain: 0.25 }), false);
});

test("a wanted set starts its first track at once, and stops when no longer wanted", () => {
  const { audios, player, run } = rig();
  player.update({ want: true, key: "comic-night", sets: fullSets, gain: 0.25 });
  assert.equal(audios[0].src, "/music/a.mp3");
  run(1);
  assert.equal(audios[0].volume > 0 && audios[0].volume <= 0.25, true);
  player.update({ want: false, key: "comic-night", sets: fullSets, gain: 0.25 });
  assert.equal(audios[0].paused, true);
});

test("near the end of a track the next one starts and the old one fades out", () => {
  const { audios, player, run } = rig();
  player.update({ want: true, key: "comic-night", sets: fullSets, gain: 0.25 });
  run(1);
  audios[0].currentTime = 183;
  run(1);
  assert.equal(audios[1].src, "/music/c.mp3", "with random at 0 the order is 0, 2, 1");
  assert.equal(audios[1].plays, 1);
  run(40);
  assert.equal(audios[0].paused, true);
  assert.equal(audios[1].volume, 0.25);
  assert.equal(player.currentKey, "comic-night");
});

test("a track listed relative to the music folder is played from /music/, whatever page is open", () => {
  assert.equal(trackFor([{ key: "k", theme: "comic", mode: "day", tracks: ["sets/k/01.mp3"] }], "k", "comic", 0), "/music/sets/k/01.mp3");
  assert.equal(trackFor([{ key: "k", theme: "comic", mode: "day", tracks: ["/music/x.mp3"] }], "k", "comic", 0), "/music/x.mp3");
});

test("a start the browser refuses is retried at the next tap, and a failed track gives the loops", async () => {
  const audios = [fakeAudio(), fakeAudio()] as [SetAudio & { plays: number }, SetAudio & { plays: number }];
  let allow = false;
  for (const audio of audios) {
    audio.play = function () {
      this.plays += 1;
      return allow ? ((this.paused = false), Promise.resolve()) : Promise.reject(new Error("NotAllowedError"));
    };
  }
  const queue: (() => void)[] = [];
  const player = createSetPlayer(
    audios,
    (callback) => queue.push(callback),
    () => 0
  );
  assert.equal(player.update({ want: true, key: "comic-night", sets: fullSets, gain: 0.25 }), true);
  await Promise.resolve();
  await Promise.resolve();
  allow = true;
  player.gesture();
  await Promise.resolve();
  await Promise.resolve();
  assert.equal(audios[0].plays, 2);
  player.fail();
  assert.equal(player.update({ want: true, key: "comic-night", sets: fullSets, gain: 0.25 }), false);
});
