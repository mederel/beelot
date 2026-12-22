// US-273: the invite confirmation /join/{code} and the friend confirmation /friends/add/{code} — nothing is
// sent before the player asks, errors stay inline, and a held seat is given up only after the question.
import assert from "node:assert/strict";
import { afterEach, beforeEach, test, vi } from "vitest";

let calls: string[] = [];
let joinStatus = 200;
let friendStatus = 200;
let close: () => void = () => {};

const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });

beforeEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  calls = [];
  joinStatus = 200;
  friendStatus = 200;
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string) => {
      calls.push(String(url));
      if (url === "/api/tables/join") {
        return joinStatus === 200 ? json({ tableId: "t9", playerToken: "tok" }) : json({ code: "table-closed", message: "This table does not exist." }, joinStatus);
      }
      if (url === "/api/friends/link") {
        return friendStatus === 200 ? json({ status: "friends", name: "Camille" }) : json({}, friendStatus);
      }
      return json({});
    })
  );
  window.scrollTo = vi.fn() as never;
  window.matchMedia = ((query: string) => ({ matches: query.includes("reduce"), media: query, addEventListener() {}, removeEventListener() {} })) as never;
  vi.resetModules();
});

afterEach(() => {
  close();
  close = () => {};
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

async function show(component: "join" | "friend", code: string, seated = false) {
  if (seated) sessionStorage.setItem("beelot.private-table-session", JSON.stringify({ tableId: "p1", playerToken: "old" }));
  const i18n = await import("$lib/i18n/i18n.svelte");
  await i18n.loadLanguage("en");
  await i18n.setLanguage("en");
  const { flushSync, mount, unmount } = await import("svelte");
  const { default: JoinTable } = await import("../../src/lib/features/tables/JoinTable.svelte");
  const { default: AddFriend } = await import("../../src/lib/features/tables/AddFriend.svelte");
  const Page = (component === "join" ? JoinTable : AddFriend) as typeof JoinTable;
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(Page, { target, props: { code } });
  close = () => unmount(app);
  flushSync();
  const submit = () => {
    target.querySelector("form")!.dispatchEvent(new SubmitEvent("submit", { cancelable: true }));
    flushSync();
  };
  const press = (label: string) => {
    const button = [...target.querySelectorAll<HTMLButtonElement>("button")].find((entry) => entry.textContent?.includes(label));
    assert.ok(button, `no button ${label}`);
    button.click();
    flushSync();
  };
  const pressInDialog = (label: string) => {
    [...document.querySelectorAll<HTMLButtonElement>("dialog button")].find((button) => button.textContent?.includes(label))!.click();
    flushSync();
  };
  return { target, submit, press, pressInDialog };
}

test("joining with the code of the address takes the player to the table", async () => {
  const { submit } = await show("join", "abc234");
  submit();
  await vi.waitFor(() => assert.match(sessionStorage.getItem("beelot.private-table-session") ?? "", /t9/));
  assert.deepEqual(calls, ["/api/tables/join"]);
  const { router } = await import("$lib/stores/router.svelte");
  assert.equal(router.path, "/online/private/table/t9");
});

test("a refused join stays on the page with the error inline", async () => {
  joinStatus = 404;
  const { router } = await import("$lib/stores/router.svelte");
  router.path = "/join/ABC234";
  const { target, submit } = await show("join", "ABC234");
  submit();
  await vi.waitFor(() => assert.match(target.textContent!, /This table does not exist/));
  assert.equal(sessionStorage.getItem("beelot.private-table-session"), null);
  assert.notEqual(router.path, "/online/private/table/t9");
});

test("a seat already held is given up only after the question", async () => {
  const { submit, pressInDialog } = await show("join", "ABC234", true);
  submit();
  assert.ok(document.querySelector("dialog[open]"), "no question");
  assert.deepEqual(calls, []);
  pressInDialog("Keep current table");
  assert.deepEqual(calls, []);
  submit();
  pressInDialog("Leave and join this table");
  await vi.waitFor(() => assert.equal(calls.length, 2));
  assert.deepEqual(calls, ["/api/tables/p1/actions", "/api/tables/join"]);
});

test("an invalid code shows the rule and no form", async () => {
  const { target } = await show("join", "AB");
  assert.match(target.textContent!, /An invitation code is six letters and digits/);
  assert.ok(!target.querySelector("form"), "a form for an invalid code");
  assert.deepEqual(calls, []);
});

test("adding a friend asks first and answers inline", async () => {
  const { target, press } = await show("friend", "ABC234");
  assert.deepEqual(calls, [], "the link was opened without asking");
  press("Add friend");
  await vi.waitFor(() => assert.match(target.textContent!, /You and Camille are friends now/));
  const requested: string[] = calls;
  assert.ok(requested.includes("/api/friends/link"));
});

test("a guest is offered sign-in instead of an error", async () => {
  friendStatus = 401;
  const { target, press } = await show("friend", "ABC234");
  press("Add friend");
  await vi.waitFor(() => assert.match(target.textContent!, /Sign in to add friends, then open the link again/));
  assert.ok(target.querySelector('a[href="/settings"]'), "no sign-in link");
});
