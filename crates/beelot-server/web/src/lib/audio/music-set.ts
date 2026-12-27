// The sets of table music (US-297): the manifest of fourteen sets, the order of tracks in a set, and the moment a track hands
// over to the next with a crossfade. Pure functions, so the player and the tests share them. When the manifest is missing or
// a set is absent, the player plays the seven loops of music.ts instead, so nothing goes silent.
import { musicTrack } from "$lib/audio/music";

export interface MusicSet {
  key: string;
  theme: string;
  mode: "day" | "night";
  tracks: string[];
}

export const CROSSFADE_SECONDS = 7;

// Reads the manifest; anything that is not a well-formed list of sets gives an empty list (and so the loops).
export function parseSets(json: unknown): MusicSet[] {
  if (!Array.isArray(json)) return [];
  return json.filter(
    (item): item is MusicSet =>
      typeof item === "object" &&
      item !== null &&
      typeof (item as MusicSet).key === "string" &&
      typeof (item as MusicSet).theme === "string" &&
      ((item as MusicSet).mode === "day" || (item as MusicSet).mode === "night") &&
      Array.isArray((item as MusicSet).tracks) &&
      (item as MusicSet).tracks.length > 0 &&
      (item as MusicSet).tracks.every((track) => typeof track === "string")
  );
}

// The track to play for a set key, or the theme's loop when the set is not there.
export function trackFor(sets: MusicSet[], key: string, theme: string, index: number): string {
  const set = sets.find((candidate) => candidate.key === key);
  if (!set) return musicTrack(theme);
  return set.tracks[index % set.tracks.length];
}

// The next track of a set; a set loops back to its first track after the last.
export function nextIndex(index: number, count: number): number {
  return count > 0 ? (index + 1) % count : 0;
}

// When to start the next track so that it fades in while the current one fades out: seven seconds before the end, or at
// once when the track is shorter than that.
export function crossfadeStartMs(durationSeconds: number): number {
  if (!Number.isFinite(durationSeconds) || durationSeconds <= 0) return 0;
  return Math.max(0, durationSeconds - CROSSFADE_SECONDS) * 1000;
}
