// Opt-in browser notifications (US-228). The choice is off by default and kept as a device setting; the browser is
// asked for permission only when the player turns the switch on. A notification is shown by the tab itself, only while
// the tab is hidden: no service worker, no push, no third-party service, and nothing kept beyond what showing it needs.
import { t } from "$lib/i18n/i18n.svelte";
import { settings } from "$lib/stores/settings.svelte";

/** Whether this browser has the Notification API at all. */
export function notificationsSupported(): boolean {
  return typeof Notification !== "undefined";
}

/** Asks the browser for notification permission; called only when the player turns the setting on. */
export async function requestNotifications(): Promise<void> {
  if (!notificationsSupported() || Notification.permission !== "default") return;
  try {
    await Notification.requestPermission();
  } catch {
    // A browser that refuses the call: the switch stays on, notifications just never show.
  }
}

/** Shows a notification only when the player opted in, the browser granted it and the tab is hidden. The tag makes a repeated notification replace the previous one. */
export function notify(title: string, tag: string): void {
  if (!settings.notifications || !notificationsSupported()) return;
  if (Notification.permission !== "granted") return;
  if (typeof document === "undefined" || document.visibilityState !== "hidden") return;
  try {
    new Notification(title, { tag });
  } catch {
    // A browser that refuses to show it: nothing to do.
  }
}

/** The notification when the player's turn arrives at a table while the tab is hidden. */
export function notifyTurn(): void {
  notify(t("Your table is waiting: it is your turn to play."), "beelot-turn");
}

/** The notification when a friend invites the player to a table while the tab is hidden. */
export function notifyInvite(from: string): void {
  notify(t("{0} invited you to a table", from), "beelot-invite");
}
