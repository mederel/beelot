// US-228: opt-in browser notifications, off by default; the browser is asked only when the player turns them on, and a
// notification is shown only while the tab is hidden.
import assert from "node:assert/strict";
import { beforeEach, test, vi } from "vitest";

class FakeNotification {
  static permission: string = "default";
  static requested = 0;
  static shown: string[] = [];
  constructor(public title: string) {
    FakeNotification.shown.push(title);
  }
  static requestPermission(): Promise<string> {
    FakeNotification.requested += 1;
    FakeNotification.permission = "granted";
    return Promise.resolve(FakeNotification.permission);
  }
}

async function load(stored: Record<string, string> = {}) {
  localStorage.clear();
  for (const [key, value] of Object.entries(stored)) localStorage.setItem(key, value);
  vi.resetModules();
  FakeNotification.permission = "default";
  FakeNotification.requested = 0;
  FakeNotification.shown = [];
  vi.stubGlobal("Notification", FakeNotification);
  return { notifications: await import("$lib/notifications"), settingsStore: await import("$lib/stores/settings.svelte") };
}

function setHidden(hiddenNow: boolean): void {
  Object.defineProperty(document, "visibilityState", { value: hiddenNow ? "hidden" : "visible", configurable: true });
}

beforeEach(() => {
  localStorage.clear();
  setHidden(true);
});

test("off by default: no notification is shown and no permission is asked", async () => {
  const { notifications, settingsStore } = await load();
  assert.equal(settingsStore.settings.notifications, false);
  FakeNotification.permission = "granted";
  notifications.notifyTurn();
  notifications.notifyInvite("Ada");
  assert.equal(FakeNotification.shown.length, 0);
  await notifications.requestNotifications();
  assert.equal(FakeNotification.requested, 0, "nothing is asked before the player opts in");
});

test("opt-in asks the browser once and is kept; opt-out is kept too", async () => {
  const { notifications, settingsStore } = await load();
  settingsStore.setNotifications(true);
  assert.equal(localStorage.getItem("beelot.notifications"), "true");
  await notifications.requestNotifications();
  assert.equal(FakeNotification.requested, 1);
  await notifications.requestNotifications();
  assert.equal(FakeNotification.requested, 1, "an already-decided browser is not asked again");
  settingsStore.setNotifications(false);
  assert.equal(localStorage.getItem("beelot.notifications"), "false");
  assert.equal(settingsStore.settings.notifications, false);
});

test("a notification is shown only when opted in, granted and the tab is hidden", async () => {
  const { notifications, settingsStore } = await load({ "beelot.notifications": "true" });
  assert.equal(settingsStore.settings.notifications, true);
  FakeNotification.permission = "granted";
  setHidden(false);
  notifications.notifyTurn();
  assert.equal(FakeNotification.shown.length, 0, "the tab is visible: no notification");
  setHidden(true);
  notifications.notifyTurn();
  assert.equal(FakeNotification.shown.length, 1);
  notifications.notifyInvite("Ada");
  assert.equal(FakeNotification.shown.length, 2);
  assert.ok(FakeNotification.shown.join(" | ").includes("Ada"));
  FakeNotification.permission = "denied";
  notifications.notifyTurn();
  assert.equal(FakeNotification.shown.length, 2, "not granted: no notification");
});
