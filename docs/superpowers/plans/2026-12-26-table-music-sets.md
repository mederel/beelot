# Table music sets (US-297) implementation plan

Spec: `docs/superpowers/specs/2026-12-26-table-music-sets-design.md`.

1. Add `setKey(theme, scheme)` and a `sets.json` reader in `crates/beelot-server/web/src/lib/audio/music.ts`, with unit tests for
   the fourteen keys.
2. Replace `musicTrack` with a per-set track list, keeping the seven loops as the fallback when no manifest is loaded.
3. Add the crossfade at the track boundary (or 8 seconds mid-track) in `createMusicPlayer`, with timing tests using the
   existing fake scheduler.
4. Wire `App.svelte` to the active theme and `settings.scheme`, so a change starts the new set.
5. Run `npm run check`, `npm run lint`, `npm test` and `npm run build` in `crates/beelot-server/web/`.
6. Open the pull request (title `feat: play the set for the active theme and scheme (US-297)`), with `Part of #793`
   and `Closes #795` on its own line, assign mederel and request review.
