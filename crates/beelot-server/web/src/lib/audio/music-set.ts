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
  // The manifest lists tracks relative to the music folder ("sets/…"): the page's own address must not change them.
  return trackPath(set.tracks[index % set.tracks.length]);
}

// The address of one listed track: relative entries are under the music folder, absolute ones are kept.
export function trackPath(track: string): string {
  return track.startsWith("/") ? track : `/music/${track}`;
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

// The order of a set: its first track, then the rest shuffled without repeats (the coordinator's pick, not E's).
export function shuffledOrder(count: number, random: () => number = Math.random): number[] {
  if (count <= 0) return [];
  const rest = Array.from({ length: count - 1 }, (_, i) => i + 1);
  for (let i = rest.length - 1; i > 0; i -= 1) {
    const j = Math.floor(random() * (i + 1));
    [rest[i], rest[j]] = [rest[j], rest[i]];
  }
  return [0, ...rest];
}

export interface SetAudio {
  src: string;
  volume: number;
  paused: boolean;
  currentTime: number;
  duration: number;
  play(): Promise<void> | void;
  pause(): void;
}

const TICK_MS = 250;
// A change of set waits for the next track boundary, or this long mid-track (US-297).
const SWITCH_AFTER_TICKS = (8 * 1000) / TICK_MS;

// Plays a set on two audio elements, one track at a time, handing over with a crossfade. It returns false when the set is not
// in the manifest, so the caller plays the theme's loop instead.
export function createSetPlayer(audios: [SetAudio, SetAudio], schedule: (callback: () => void, ms: number) => unknown, random: () => number = Math.random) {
  let current = 0;
  let set: MusicSet | null = null;
  let pending: MusicSet | null = null;
  let pendingTicks = 0;
  let order: number[] = [];
  let position = 0;
  let target = 0;
  let handedOver = false;
  let running = false;
  let loop = 0;
  let blocked = false;
  let failed = false;

  const trackOf = () => trackPath(set!.tracks[order[position]]);
  const step = () => Math.max(target, 0.05) * (TICK_MS / (CROSSFADE_SECONDS * 1000));

  function startSet(next: MusicSet, audio: SetAudio) {
    set = next;
    pending = null;
    order = shuffledOrder(next.tracks.length, random);
    position = 0;
    audio.src = trackOf();
    audio.volume = 0;
    start(audio);
  }

  // A start the browser refuses (autoplay, before a tap) is kept, and the next tap or key retries it.
  function start(audio: SetAudio) {
    const attempt = audio.play();
    if (attempt && typeof attempt.then === "function") {
      attempt.then(
        () => {
          blocked = false;
        },
        () => {
          blocked = true;
        }
      );
    }
  }

  function handOver() {
    const outgoing = audios[current];
    current = 1 - current;
    const incoming = audios[current];
    if (pending) {
      startSet(pending, incoming);
    } else {
      position = nextIndex(position, order.length);
      incoming.src = trackOf();
      incoming.volume = 0;
      start(incoming);
    }
    handedOver = true;
    return outgoing;
  }

  function tick(token: number) {
    if (token !== loop || !running) return;
    const playing = audios[current];
    const other = audios[1 - current];
    if (handedOver) {
      other.volume = Math.max(0, other.volume - step());
      playing.volume = Math.min(target, playing.volume + step());
      if (other.volume === 0) {
        other.pause();
        handedOver = false;
      }
    } else {
      playing.volume = Math.min(target, playing.volume + step());
      if (pending) pendingTicks += 1;
      const boundary = playing.duration > 0 && playing.currentTime >= crossfadeStartMs(playing.duration) / 1000;
      const ended = playing.duration > 0 && playing.currentTime >= playing.duration - 0.05;
      const forced = pending !== null && pendingTicks >= SWITCH_AFTER_TICKS;
      if (boundary || ended || forced) {
        pendingTicks = 0;
        handOver();
      }
    }
    schedule(() => tick(token), TICK_MS);
  }

  return {
    update({ want, key, sets, gain }: { want: boolean; key: string; sets: MusicSet[]; gain: number }): boolean {
      target = gain;
      if (!want) {
        running = false;
        loop += 1;
        for (const audio of audios) audio.pause();
        return true;
      }
      const found = sets.find((candidate) => candidate.key === key);
      // A set that is missing or failed to load gives the loops: the caller plays them.
      if (!found || failed) return false;
      if (!running) {
        running = true;
        loop += 1;
        startSet(found, audios[current]);
        schedule(() => tick(loop), TICK_MS);
        return true;
      }
      if (set?.key !== found.key && pending?.key !== found.key) {
        pending = found;
        pendingTicks = 0;
      }
      return true;
    },
    // A tap or a key press retries a start the browser refused.
    gesture() {
      if (blocked && running) {
        const audio = audios[current];
        if (audio.paused) start(audio);
      }
    },
    // A track that cannot load: the sets stop, and the caller plays the loops from now on.
    fail() {
      failed = true;
      running = false;
      loop += 1;
      for (const audio of audios) audio.pause();
    },
    get currentKey(): string | null {
      return set?.key ?? null;
    }
  };
}
