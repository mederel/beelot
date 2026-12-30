// The match end (US-093): after a party, "View table" returns to the table the party was played at, not to the home screen.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { test, vi } from "vitest";
import MatchEnd from "../../src/table/MatchEnd.svelte";

test("the match end returns to the table, and the home screen is under More", () => {
  const target = document.createElement("div");
  document.body.append(target);
  const dismissMatchEnd = vi.fn();
  const game = {
    matchEnd: {
      iWon: true,
      winner: "North–South",
      ranking: undefined,
      podium: [{ team: "North–South", names: ["Emile"], score: 1000, place: 1 }],
      recap: { rounds: 3, biggestRound: null, announcements: [] },
      rematch: { state: "idle", names: [] },
      goal: undefined,
      offer: false,
      feedback: false,
      solo: true
    },
    matchEndAnimate: false,
    coiffeurSlate: null,
    slateTeams: [],
    debugFileBusy: false,
    dismissMatchEnd,
    dismissOffer: vi.fn(),
    rematch: vi.fn(),
    downloadDebugFile: vi.fn()
  } as any;
  const app = mount(MatchEnd, { target, props: { game } });
  flushSync();
  try {
    const primary = [...document.querySelectorAll<HTMLElement>(".actions button")];
    assert.ok(!document.querySelector('.actions a[href="/"]'), "the primary actions do not go to the home screen");
    const view = primary.find((element) => element.textContent?.includes("View table"));
    assert.ok(view, "View table is a primary action");
    view.click();
    assert.equal(dismissMatchEnd.mock.calls.length, 1, "View table closes the match end on the table");
    document.querySelector<HTMLButtonElement>(".more-toggle")!.click();
    flushSync();
    const home = document.querySelector<HTMLAnchorElement>('#match-more a[href="/"]');
    assert.ok(home, "Back to home is under More");
    assert.equal(home.textContent?.trim(), "Back to home");
  } finally {
    unmount(app);
    target.remove();
  }
});
