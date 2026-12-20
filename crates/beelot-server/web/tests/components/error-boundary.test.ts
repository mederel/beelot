// US-268: a part whose script does not arrive says so and is asked for again, without clearing anything.
import assert from "node:assert/strict";
import { createRawSnippet, mount, unmount } from "svelte";
import { test, vi } from "vitest";
import ErrorBoundary from "$lib/features/play/ErrorBoundary.svelte";

test("a failed load offers Retry, which loads again", async () => {
  localStorage.setItem("beelot.theme", "ruby");
  const load = vi.fn().mockRejectedValueOnce(new Error("offline")).mockResolvedValue({ default: "page" });
  const children = createRawSnippet((component: () => string) => ({ render: () => `<p>loaded ${component()}</p>` }));
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(ErrorBoundary as never, { target, props: { load, children } });
  await vi.waitFor(() => assert.ok(target.querySelector('[role="alert"]'), "no error shown"));
  target.querySelector("button")!.click();
  await vi.waitFor(() => assert.match(target.textContent ?? "", /loaded page/));
  assert.equal(load.mock.calls.length, 2);
  assert.equal(localStorage.getItem("beelot.theme"), "ruby");
  unmount(app);
  target.remove();
});
