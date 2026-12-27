# Table music sets, playing the set for the active theme and scheme (US-297)

Issue: #795 (US-297). Part of phase 25 (#793 to #799).

## What it does

The table plays the set that matches the active colour theme and the active light or dark scheme. Each set is a list of
mp3 tracks at 128 kbps, seven per set, fourteen sets in all (seven themes, day and night). Only the set in use is loaded,
and each track is fetched when the player reaches it.

## Rules

- A theme and scheme map to one set key: `<theme>-<day|night>`. The scheme is `day` for light and `night` for dark.
  The theme names are the seven table themes in `MUSIC_THEMES`.
- The sets come from a manifest, `sets.json`, served next to the tracks. Each entry gives the key, theme, mode and the
  track paths. The manifest is the only place the track list is written down.
- Changing the theme or the scheme crossfades to the new set at the next track boundary, or after 8 seconds if mid-track.
- Each track ends with a 6 to 8 second crossfade into the next, with no gap. A set loops in the order of its tracks.
- Music stays off by default. The first track starts at the next tap, as today (see `audio/music.ts`).
- The seven current loops stay as the fallback until E approves the new sets, then they go with their tests (US-296).

## Where the tracks come from

The tracks are not in git. They are published as a separate release (see the hosting decision in the thread) and the
server fetches them at deploy. This story only needs the URL base to be a setting, so that the player works with any host.

## Tests

- the set chosen for each theme and scheme (fourteen cases),
- the crossfade timing: the switch waits for the track boundary, or 8 seconds mid-track,
- the start after a refused autoplay (already covered by the current player; kept).

## Out of scope

The mute button (US-298), the mobile data limits (US-299), the rights record (US-301).
