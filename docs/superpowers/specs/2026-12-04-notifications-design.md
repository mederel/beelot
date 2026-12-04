# Opt-in browser notifications (US-228)

## Goal

A player who left the tab gets a browser notification when it is their turn at a table, or when a friend invites them to
a table, after opting in once in Settings. Nothing is asked of the browser before the player turns the switch on.

## Design

- The choice is a device setting, off by default, kept under the `beelot.notifications` key (`lib/storage.ts` KEYS,
  read and written by `lib/stores/settings.svelte.ts` as `settings.notifications` / `setNotifications`). Turning the
  switch on in Settings calls `Notification.requestPermission()`; turning it off never asks anything.
- `lib/notifications.ts` is the only place that touches the `Notification` API. `notify(title, tag)` shows a
  notification only when the setting is on, `Notification.permission === "granted"` and
  `document.visibilityState === "hidden"`. The tags (`beelot-turn`, `beelot-invite`) make a repeated notification
  replace the previous one instead of stacking.
- Your turn: `game.svelte.ts`'s `showStatus` already reports every table status with `myTurn` (auction and play);
  `noteTurn` sends one notification per turn (a flag resets when the turn passes) through `notifyTurn()`.
- A friend's invitation: `friends.svelte.ts`'s `loadFriends` already detects fresh invites; it calls
  `notifyInvite(from)` with the friend's name.
- No service worker, no push, no third-party service: the tab itself shows the notification while it is hidden (not
  closed). Nothing is stored or sent beyond the setting itself. The privacy policy's storage section names the new key
  and says so, in English, French and Dutch (the storage test checks the key is named).
- The texts are `t()` literals, so the i18n coverage test requires them in every UI language; they are added at the end
  of each language's dictionary.

## Files

- `web/src/lib/storage.ts`: the `beelot.notifications` key.
- `web/src/lib/stores/settings.svelte.ts`: `settings.notifications` (default false) and `setNotifications`.
- `web/src/lib/notifications.ts` (new): `notificationsSupported`, `requestNotifications`, `notify`, `notifyTurn`, `notifyInvite`.
- `web/src/pages/Settings.svelte`: the "Notifications" switch in "At the table".
- `web/src/table/game.svelte.ts`: `noteTurn` called from `showStatus`.
- `web/src/lib/stores/friends.svelte.ts`: `notifyInvite` on a fresh invite.
- `web/src/lib/i18n/{ar,bg,de,el,fr,hy,it,nl}.ts`: the four new texts.
- `web/public/privacy-policy.json`: the key and the no-third-party sentence (en, fr, nl).
- Tests: `web/tests/stores/settings.test.ts` (default off, opt-in/opt-out persisted), `web/tests/stores/notifications.test.ts`
  (new: permission asked only on opt-in; shown only when on + granted + hidden), `web/tests/storage/storage.test.ts`
  (the key is listed).

## Out of scope

Marketing messages and email (the story rules them out), and notifications while the tab is closed, which would need a
push service (a third party, also ruled out).
