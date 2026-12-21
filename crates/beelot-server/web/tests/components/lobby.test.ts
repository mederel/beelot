// The lobby of a private table (US-252): its code is copied, and its invite link drawn as a QR code.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, test, vi } from "vitest";

const snapshot = JSON.parse(readFileSync("../tests/contract/lobby_waiting.json", "utf8"));
const CODE: string = snapshot.table.invitationCode;
const table = vi.fn(async () => structuredClone(snapshot));
vi.mock("$lib/api/client", () => ({
  api: { act: vi.fn(), table, analysis: vi.fn(async () => null), explanations: vi.fn(async () => []), hint: vi.fn() },
  ApiError: class extends Error {},
  apiJson: vi.fn(async () => ({})),
  currentSnapshot: table,
  forgetTableSession: vi.fn(),
  setPrivateSession: vi.fn(),
  tableRequest: vi.fn(),
  tableToken: vi.fn(() => "token")
}));
vi.mock("../../src/table/stream", () => ({ openTableStream: vi.fn(), closeTableStream: vi.fn() }));
vi.mock("$lib/audio/sfx", async (original) => ({ ...(await original<object>()), sfx: { play: vi.fn(), setEnabled: vi.fn(), enabled: () => true } }));
vi.mock("$lib/fx/particles", () => ({ burst: vi.fn() }));

const ID = snapshot.table.id as string;
let unmountAll: () => void = () => {};
let destroy: () => void = () => {};
const writeText = vi.fn();

beforeEach(() => {
  localStorage.clear();
  localStorage.setItem("beelot.language", "en");
  localStorage.setItem("beelot.effects", "off");
  writeText.mockReset().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });
  window.scrollTo = vi.fn() as never;
  window.matchMedia = ((query: string) => ({ matches: false, media: query, addEventListener() {}, removeEventListener() {} })) as never;
  vi.resetModules();
});

afterEach(() => {
  unmountAll();
  destroy();
  vi.doUnmock("uqr");
  document.body.replaceChildren();
});

async function lobby() {
  const path = `/online/private/table/${ID}`;
  history.replaceState({}, "", path);
  const { router } = await import("$lib/stores/router.svelte");
  router.path = path;
  const { mount, unmount } = await import("svelte");
  const { default: View } = await import("../../src/table/TableView.svelte");
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(View, { target, props: { id: ID, phase: "online" } });
  unmountAll = () => unmount(app);
  destroy = () => {};
  await vi.waitFor(() => assert.ok(target.querySelector("section.lobby .code"), "no lobby"));
  return target;
}

function button(target: HTMLElement, label: string): HTMLButtonElement {
  const found = [...target.querySelectorAll("button")].find((each) => each.textContent?.trim() === label);
  assert.ok(found, `no button "${label}"`);
  return found;
}

test("Copy puts the code on the clipboard and says so", async () => {
  const target = await lobby();
  button(target, "Copy").click();
  await vi.waitFor(() => button(target, "Copied"));
  assert.deepEqual(writeText.mock.calls, [[CODE]]);
});

test("a refused clipboard says nothing was copied, and the code stays on screen", async () => {
  writeText.mockRejectedValue(new Error("denied"));
  const target = await lobby();
  button(target, "Copy").click();
  await new Promise((resolve) => setTimeout(resolve, 20));
  button(target, "Copy");
  assert.equal(target.querySelector("section.lobby .code")?.textContent, CODE);
});

test("QR code draws the invite link", async () => {
  const target = await lobby();
  button(target, "QR code").click();
  await vi.waitFor(() => assert.ok(target.querySelector('dialog svg[role="img"] path')?.getAttribute("d"), "no QR code"));
});

test("a QR library that does not load is said, not left blank", async () => {
  vi.doMock("uqr", () => {
    throw new Error("offline");
  });
  const target = await lobby();
  button(target, "QR code").click();
  await vi.waitFor(() => assert.ok(target.textContent?.includes("The QR code could not be drawn. Copy the link instead."), "no failure text"));
});

test("the seats of the lobby are on the felt, the viewer's own at the bottom, and the panel lists none", async () => {
  const target = await lobby();
  const slots = [...target.querySelectorAll(".felt .seat-slot")];
  assert.equal(slots.length, 4, "one seat slot per seat of the table");
  assert.ok(!target.querySelector("section.lobby .seats"), "the panel lists the seats");
  const you = slots.find((slot) => slot.querySelector(".seat.you"));
  assert.ok(you?.classList.contains("bottom"), "the viewer's seat is not at the bottom");
  assert.deepEqual(slots.map((slot) => slot.querySelector(".seat")?.getAttribute("data-position")).sort(), ["0", "1", "2", "3"]);
});

test("a free seat on the felt says Sit here and sends its position", async () => {
  const target = await lobby();
  const sit = [...target.querySelectorAll<HTMLButtonElement>(".felt button.sit")];
  assert.equal(sit.length, 2, "one button for each of the two free seats");
  sit[0].click();
  const { api } = await import("$lib/api/client");
  await vi.waitFor(() =>
    assert.ok(
      (api.act as ReturnType<typeof vi.fn>).mock.calls.some((call) => JSON.stringify(call).includes('"seat"')),
      "no seat action sent"
    )
  );
});

test("someone who is not seated sees the seats and no Sit here", async () => {
  const watcher = structuredClone(snapshot);
  for (const seat of watcher.table.seats) seat.you = false;
  table.mockImplementationOnce(async () => structuredClone(watcher));
  const target = await lobby();
  assert.equal(target.querySelectorAll(".felt .seat-slot").length, 4);
  assert.equal(target.querySelectorAll(".felt button.sit").length, 0);
});
