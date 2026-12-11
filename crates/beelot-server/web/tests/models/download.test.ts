// Saving the game file (US-262): the file name the server gives, and the temporary link that downloads it.
import assert from "node:assert/strict";
import { afterEach, test, vi } from "vitest";
import { fileNameOf, saveBlob } from "$lib/models/download";

afterEach(() => vi.restoreAllMocks());

test("the file name comes from the attachment header", () => {
  assert.equal(fileNameOf('attachment; filename="beelot-game-classic-2026-12-11.json"'), "beelot-game-classic-2026-12-11.json");
  assert.equal(fileNameOf("attachment; filename=game.json"), "game.json");
});

test("a missing or unsafe name falls back to a plain one", () => {
  for (const header of [null, "", "attachment", 'attachment; filename="../../etc/passwd"', 'attachment; filename=".hidden"', 'attachment; filename="a b.json"']) {
    assert.equal(fileNameOf(header), "beelot-game.json", String(header));
  }
});

test("the blob is downloaded through a link that is removed afterwards", () => {
  vi.useFakeTimers();
  const created = vi.fn(() => "blob:game");
  const revoked = vi.fn();
  vi.stubGlobal("URL", Object.assign(URL, { createObjectURL: created, revokeObjectURL: revoked }));
  let clicked: HTMLAnchorElement | null = null;
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (this: HTMLAnchorElement) {
    clicked = this;
  });
  saveBlob(new Blob(["{}"]), "game.json");
  assert.equal(created.mock.calls.length, 1);
  assert.equal(clicked!.download, "game.json");
  assert.equal(clicked!.getAttribute("href"), "blob:game");
  assert.equal(document.body.contains(clicked), false);
  vi.runAllTimers();
  assert.deepEqual(revoked.mock.calls, [["blob:game"]]);
  vi.useRealTimers();
  vi.unstubAllGlobals();
});
