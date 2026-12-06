// The look kept with the account (US-235): a signed-in player's avatar and card faces follow them to a device; an account
// with no choice takes the device's; a guest's choice is never sent.
import assert from "node:assert/strict";
import { beforeEach, test, vi } from "vitest";

const apiJson = vi.fn();
vi.mock("$lib/api/client", () => ({ apiJson, apiResponse: vi.fn(), jsonBody: (body: unknown) => ({ body: JSON.stringify(body) }) }));
vi.mock("$lib/stores/friends.svelte", () => ({ startFriendsPolling: vi.fn() }));
vi.mock("$lib/stores/goals.svelte", () => ({ loadGoals: vi.fn() }));

async function load(stored: Record<string, string> = {}) {
  localStorage.clear();
  for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
  vi.resetModules();
  apiJson.mockReset();
  const settings = await import("$lib/stores/settings.svelte");
  const account = await import("$lib/stores/account.svelte");
  return { ...settings, ...account };
}

beforeEach(() => localStorage.clear());

test("the account's choice replaces the device's", async () => {
  const store = await load({ "beelot.avatar": "bee" });
  apiJson.mockResolvedValueOnce({ signedIn: true, name: "Ana", avatar: "owl", cardFaces: "spanish" }).mockResolvedValue({ hidden: false });
  await store.loadAccount();
  assert.equal(store.settings.avatar, "owl");
  assert.equal(store.settings.cardFaces, "spanish");
  assert.equal(localStorage.getItem("beelot.avatar"), "owl");
});

test("an account with no choice keeps the device's and stores it", async () => {
  const store = await load({ "beelot.avatar": "bee", "beelot.card-faces": "belgian" });
  apiJson.mockResolvedValueOnce({ signedIn: true, name: "Ana" }).mockResolvedValue({ hidden: false });
  await store.loadAccount();
  assert.equal(store.settings.avatar, "bee");
  const put = apiJson.mock.calls.find(([url]) => url === "/api/account/look");
  assert.ok(put, "the look is sent to the account");
  assert.deepEqual(JSON.parse(put[1].body), { avatar: "bee", cardFaces: "belgian" });
});

test("a guest's choice stays on the device", async () => {
  const store = await load({ "beelot.avatar": "bee" });
  apiJson.mockResolvedValueOnce({ signedIn: false });
  await store.loadAccount();
  await store.saveLook();
  assert.equal(apiJson.mock.calls.filter(([url]) => url === "/api/account/look").length, 0);
  assert.equal(store.settings.avatar, "bee");
});

test("the default faces are sent as no choice", async () => {
  const store = await load();
  apiJson.mockResolvedValueOnce({ signedIn: true, name: "Ana", avatar: "owl" }).mockResolvedValue({ hidden: false });
  await store.loadAccount();
  apiJson.mockClear();
  apiJson.mockResolvedValue({});
  store.setCardFaces("french");
  await store.saveLook();
  const put = apiJson.mock.calls.find(([url]) => url === "/api/account/look")!;
  assert.deepEqual(JSON.parse(put[1].body), { avatar: "owl", cardFaces: null });
});
