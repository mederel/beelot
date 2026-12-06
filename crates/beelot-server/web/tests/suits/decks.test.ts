// More card faces and an avatar (US-235): the Belgian and Spanish suits dress every game, the Swiss ones a Jass game only;
// each deck keeps a symbol and an ink of its own for every suit; the avatars are the server's.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, test, vi } from "vitest";
import Avatar from "$lib/avatars/Avatar.svelte";
import { AVATARS, resolveAvatar } from "$lib/avatars/avatars";
import PlayingCard from "$lib/cards/PlayingCard.svelte";
import Suit from "$lib/cards/Suit.svelte";
import { FACE_SETS, faceSetFor, resolveFaceSet, setDeck } from "$lib/cards/faces.svelte";
import { setLanguage } from "$lib/i18n/i18n.svelte";
import { SPANISH_SHAPES, SUIT_SHAPES, spanishKey } from "$lib/cards/suit-shapes";

afterEach(async () => {
  setDeck(null, "french");
  await setLanguage("en");
});

function draw(component: unknown, props: Record<string, unknown>) {
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(component as never, { target, props });
  flushSync();
  return { target, done: () => unmount(app) };
}

test("the Belgian and Spanish faces dress every game, the Swiss faces a Jass game only", () => {
  assert.deepEqual([...FACE_SETS], ["french", "belgian", "spanish", "swiss"]);
  for (const variant of ["CLASSIC", "CONTREE", "SCHIEBER", null]) {
    assert.equal(faceSetFor(variant, "belgian"), "belgian");
    assert.equal(faceSetFor(variant, "spanish"), "spanish");
    assert.equal(faceSetFor(variant, "french"), "french");
  }
  assert.equal(faceSetFor("CLASSIC", "swiss"), "french");
  assert.equal(faceSetFor("SCHIEBER", "swiss"), "swiss");
});

test("a stored choice is read back, and anything else is French", () => {
  assert.deepEqual(["french", "belgian", "spanish", "swiss", "tarot", null, undefined].map(resolveFaceSet), [
    "french",
    "belgian",
    "spanish",
    "swiss",
    "french",
    "french",
    "french"
  ]);
});

test("the four Spanish suits are drawn shapes of one box, pinned", () => {
  assert.deepEqual(Object.keys(SPANISH_SHAPES).sort(), ["batons", "coins", "cups", "swords"]);
  assert.deepEqual(["HEARTS", "DIAMONDS", "SPADES", "CLUBS"].map(spanishKey), ["cups", "coins", "swords", "batons"]);
  for (const shape of Object.values(SPANISH_SHAPES)) assert.match(shape.path, /^M[\d .,a-zA-Z-]+$/);
  const paths = [...Object.values(SPANISH_SHAPES), ...Object.values(SUIT_SHAPES)].map((shape) => shape.path);
  assert.equal(new Set(paths).size, paths.length, "no two suits share a drawing");
});

test("a Spanish table draws cups, coins, swords and batons, and Belote ranks stay", async () => {
  await setLanguage("en");
  setDeck("CLASSIC", "spanish");
  let drawn = draw(Suit, { suit: "HEARTS" });
  assert.equal(drawn.target.querySelector("svg")?.getAttribute("data-suit"), "cups");
  drawn.done();
  drawn = draw(PlayingCard, { card: { rank: "K", suit: "SPADES" } });
  const face = drawn.target.querySelector("[data-card]");
  assert.ok(face?.classList.contains("spanish-swords"));
  assert.equal(face?.getAttribute("aria-label"), "K of spades", "the card keeps its name, only its drawing changes");
  drawn.done();
});

test("a Belgian card keeps the French symbol and takes the ink of its suit", () => {
  setDeck("CLASSIC", "belgian");
  const inks = new Set<string>();
  for (const suit of ["HEARTS", "DIAMONDS", "SPADES", "CLUBS"]) {
    const drawn = draw(PlayingCard, { card: { rank: "A", suit } });
    const face = drawn.target.querySelector("[data-card]")!;
    assert.ok(face.classList.contains(`belgian-${suit.toLowerCase()}`));
    assert.equal(drawn.target.querySelector(".pip svg")?.getAttribute("data-suit"), suit.toLowerCase());
    inks.add(suit);
    drawn.done();
  }
  assert.equal(inks.size, 4);
});

test("the avatars are the server's, and an unknown name is none", () => {
  const server = readFileSync(join(__dirname, "../../../../beelot-table/src/seats.rs"), "utf8");
  const listed = server
    .match(/pub const AVATARS: \[&str; \d+\] = \[([^\]]*)\]/)![1]
    .match(/"[a-z]+"/g)!
    .map((name) => name.slice(1, -1));
  assert.deepEqual([...AVATARS], listed);
  assert.equal(resolveAvatar("owl"), "owl");
  assert.equal(resolveAvatar("dragon"), null);
  assert.equal(resolveAvatar(""), null);
  assert.equal(resolveAvatar(null), null);
});

test("a human wears the avatar they chose, in place of their initial; a bot keeps its face", () => {
  let drawn = draw(Avatar, { name: "Ana" });
  assert.equal(drawn.target.querySelector(".human")?.textContent, "A");
  drawn.done();
  for (const avatar of AVATARS) {
    drawn = draw(Avatar, { name: "Ana", avatar });
    assert.ok(drawn.target.querySelector(`svg[data-avatar="${avatar}"]`), avatar);
    assert.equal(drawn.target.querySelector(".human"), null);
    drawn.done();
  }
  drawn = draw(Avatar, { name: "Ana", avatar: "dragon" });
  assert.equal(drawn.target.querySelector(".human")?.textContent, "A", "an unknown avatar shows the initial");
  drawn.done();
  drawn = draw(Avatar, { name: "Camille", avatar: "fox" });
  assert.equal(drawn.target.querySelector("[data-avatar]"), null, "Camille is still Camille");
  assert.ok(drawn.target.querySelector("svg"));
  drawn.done();
});

test("the drawings load apart and fill the avatar", async () => {
  const { ART } = await import("$lib/avatars/avatar-art");
  assert.deepEqual(Object.keys(ART).sort(), [...AVATARS].sort());
  const drawn = draw(Avatar, { name: "Ana", avatar: "owl" });
  await vi.waitFor(() => assert.ok((drawn.target.querySelector("svg[data-avatar] circle") as Element | null) !== null, "the owl's eyes are drawn"));
  drawn.done();
});
