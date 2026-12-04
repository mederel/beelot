# US-228 plan: opt-in browser notifications

Design: `docs/superpowers/specs/2026-12-04-notifications-design.md`. Issue: #554.

1. `web/src/lib/storage.ts`: add `notifications: "beelot.notifications"` to KEYS.
2. `web/src/lib/stores/settings.svelte.ts`: `notifications` in the settings state (default false), `setNotifications`.
3. `web/src/lib/notifications.ts` (new): `requestNotifications`, `notify`, `notifyTurn`, `notifyInvite`.
4. `web/src/pages/Settings.svelte`: the switch in "At the table"; on opt-in, ask the browser.
5. `web/src/table/game.svelte.ts`: `noteTurn` from `showStatus`, once per turn.
6. `web/src/lib/stores/friends.svelte.ts`: `notifyInvite` on a fresh invite.
7. The four new texts in `web/src/lib/i18n/{ar,bg,de,el,fr,hy,it,nl}.ts`.
8. `web/public/privacy-policy.json`: name `beelot.notifications` and state no third-party service, no data kept (en, fr, nl).
9. Tests: `settings.test.ts`, new `notifications.test.ts`, `storage.test.ts` key list.
10. This plan and the spec; the backlog's Phase 22 notes the delivery.

Verify: `cd crates/beelot-server/web && npm run test` (vitest: settings, notifications, storage, i18n coverage),
`npm run check`, `npm run lint`, `npm run build`. Not run here: the e2e suite (needs the built app and browsers).
