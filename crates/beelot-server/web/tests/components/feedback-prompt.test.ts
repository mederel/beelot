// "Was this game fun?" at the end of a match (US-245): an answer is sent once and thanked, "Not now" only closes it.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { afterEach, beforeEach, test, vi } from "vitest";
import FeedbackPrompt from "../../src/table/FeedbackPrompt.svelte";

vi.mock("$lib/audio/sfx", () => ({ sfx: { play: vi.fn(), setEnabled: vi.fn(), enabled: () => true } }));

let target: HTMLElement;
let app: Record<string, unknown> | null = null;

beforeEach(() => {
  target = document.createElement("div");
  document.body.append(target);
});

afterEach(() => {
  if (app) unmount(app);
  app = null;
  target.remove();
});

const buttons = () => [...target.querySelectorAll("button")];
const press = (label: string) =>
  buttons()
    .find((button) => button.textContent?.trim() === label)!
    .click();

test("Yes and No are answers, and the question is replaced by a thanks", () => {
  const game = { answerFun: vi.fn(), closeFeedback: vi.fn() };
  app = mount(FeedbackPrompt, { target, props: { game: game as never } });
  assert.deepEqual(
    buttons().map((button) => button.textContent?.trim()),
    ["Yes", "No", "Not now"]
  );
  press("Yes");
  flushSync();
  assert.deepEqual(game.answerFun.mock.calls, [[true]]);
  assert.equal(buttons().length, 0);
  assert.match(target.textContent ?? "", /Thanks for your answer/);
});

test("Not now closes the question without an answer", () => {
  const game = { answerFun: vi.fn(), closeFeedback: vi.fn() };
  app = mount(FeedbackPrompt, { target, props: { game: game as never } });
  press("Not now");
  assert.equal(game.answerFun.mock.calls.length, 0);
  assert.equal(game.closeFeedback.mock.calls.length, 1);
});
