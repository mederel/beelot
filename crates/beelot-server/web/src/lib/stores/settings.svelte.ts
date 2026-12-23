// The player's settings, kept on the device under the same keys as before US-198 (`beelot.*`), so nobody loses a choice.
// Blocked storage keeps a choice for the page only. The look follows them through attributes on <html>: `data-effects`,
// `data-pace` and `data-theme`, which the stylesheet and the components read.
import { sfx } from "$lib/audio/sfx";
import { KEYS, local } from "$lib/storage";
import { readColorScheme, writeColorScheme, type ColorScheme } from "$lib/models/color-scheme";
import { MUSIC_KEY, MUSIC_VOLUME_KEY, musicEnabled, musicVolumeLevel, type MusicVolume } from "$lib/audio/music";
import { setVibration, vibrationEnabled } from "$lib/fx/haptics";
import {
  readUnlockedThemes,
  resolveEffectsLevel,
  resolvePace,
  resolveTextSize,
  resolveTheme,
  saveUnlockedThemes,
  type EffectsLevel,
  type Pace,
  type TextSize
} from "$lib/models/prefs";
import { paceDelay, type DelayName } from "$lib/models/prefs";
import { resolveFaceSet, type FaceSet } from "$lib/cards/faces.svelte";
import { resolveAvatar, type AvatarId } from "$lib/avatars/avatars";
import { loadCafeFont } from "$lib/design-system/cafe-font";

const read = (key: string): string | null => local.getItem(key);
const write = (key: string, value: string): void => void local.setItem(key, value);

const unlocked = readUnlockedThemes(local);
// The player's own choice of effects, which the system's request overrides only while it lasts.
let chosenEffects = read(KEYS.effects);

/** The system asks for less motion (the page may be loaded where matchMedia does not exist: a test, a worker). */
function systemReducesMotion(): boolean {
  return typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
}

export const settings = $state({
  effects: resolveEffectsLevel(chosenEffects, read(KEYS.reducedMotion), systemReducesMotion()) as EffectsLevel,
  scheme: readColorScheme(local),
  pace: resolvePace(read(KEYS.pace)) as Pace,
  textSize: resolveTextSize(read(KEYS.textSize)) as TextSize,
  cardFaces: resolveFaceSet(read(KEYS.cardFaces)) as FaceSet,
  avatar: resolveAvatar(read(KEYS.avatar)) as AvatarId | null,
  theme: resolveTheme(read(KEYS.theme), unlocked),
  unlocked,
  sound: read(KEYS.soundEnabled) !== "false",
  music: musicEnabled(read(MUSIC_KEY)),
  musicVolume: musicVolumeLevel(read(MUSIC_VOLUME_KEY)) as MusicVolume,
  reactions: read(KEYS.reactionsEnabled) !== "false",
  botComments: read(KEYS.botComments) !== "false",
  // Confirm before playing (US-270): off by default.
  confirmPlay: read(KEYS.confirmPlay) === "true",
  // Opt-in browser notifications (US-228): off by default.
  notifications: read(KEYS.notifications) === "true",
  vibration: vibrationEnabled()
});

export function applySettings(): void {
  const root = document.documentElement;
  root.dataset.effects = settings.effects;
  root.dataset.pace = settings.pace;
  root.dataset.theme = settings.theme;
  // Café (US-280): Fraunces is fetched only for Dusk and Grove.
  void loadCafeFont(settings.theme);
  root.dataset.textSize = settings.textSize;
  // With System, the stylesheet's media query alone decides.
  if (settings.scheme === "system") delete root.dataset.scheme;
  else root.dataset.scheme = settings.scheme;
}

export function setColorScheme(scheme: ColorScheme): void {
  settings.scheme = scheme;
  writeColorScheme(local, scheme);
  applySettings();
}

/** Follows the system's request for less motion while the page is open; returns the way to stop. */
export function startMotionPreference(): () => void {
  if (typeof matchMedia !== "function") return () => {};
  const query = matchMedia("(prefers-reduced-motion: reduce)");
  const update = () => {
    settings.effects = resolveEffectsLevel(chosenEffects, read(KEYS.reducedMotion), query.matches);
    applySettings();
  };
  query.addEventListener("change", update);
  update();
  return () => query.removeEventListener("change", update);
}

export function setEffects(level: EffectsLevel): void {
  chosenEffects = level;
  settings.effects = resolveEffectsLevel(level, null, systemReducesMotion());
  write(KEYS.effects, level);
  try {
    local.removeItem(KEYS.reducedMotion);
  } catch {
    /* nothing to remove */
  }
  applySettings();
}

export function setPace(pace: Pace): void {
  settings.pace = pace;
  write(KEYS.pace, pace);
  applySettings();
}

/** The text size of the whole interface (US-236). */
export function setTextSize(size: TextSize): void {
  settings.textSize = resolveTextSize(size);
  write(KEYS.textSize, settings.textSize);
  applySettings();
}

/** The avatar of the player's seat (US-235), or null for the initial. */
export function setAvatar(avatar: string | null): void {
  settings.avatar = resolveAvatar(avatar);
  if (settings.avatar) write(KEYS.avatar, settings.avatar);
  else
    try {
      local.removeItem(KEYS.avatar);
    } catch {
      /* nothing to remove */
    }
}

/** The faces of the cards (US-220, US-235). */
export function setCardFaces(faces: FaceSet): void {
  settings.cardFaces = resolveFaceSet(faces);
  write(KEYS.cardFaces, settings.cardFaces);
}

export function setTheme(theme: string): void {
  settings.theme = resolveTheme(theme, settings.unlocked);
  write(KEYS.theme, settings.theme);
  applySettings();
}

export function setUnlocked(themes: string[]): void {
  settings.unlocked = themes;
  saveUnlockedThemes(local, themes);
  settings.theme = resolveTheme(read(KEYS.theme) ?? settings.theme, themes);
  applySettings();
}

export function setSound(on: boolean): void {
  settings.sound = on;
  sfx.setEnabled(on);
}

export function setMusic(on: boolean): void {
  settings.music = on;
  write(MUSIC_KEY, String(on));
}

export function setMusicVolume(level: MusicVolume): void {
  settings.musicVolume = level;
  write(MUSIC_VOLUME_KEY, level);
}

export function setReactions(on: boolean): void {
  settings.reactions = on;
  write(KEYS.reactionsEnabled, String(on));
}

export function setBotComments(on: boolean): void {
  settings.botComments = on;
  write(KEYS.botComments, String(on));
}

export function setConfirmPlay(on: boolean): void {
  settings.confirmPlay = on;
  write(KEYS.confirmPlay, String(on));
}

/** Opt-in browser notifications (US-228): off by default; the browser is asked for permission only when the player turns them on. */
export function setNotifications(on: boolean): void {
  settings.notifications = on;
  write(KEYS.notifications, String(on));
}

export function setVibrationSetting(on: boolean): void {
  settings.vibration = on;
  setVibration(on);
}

// A pause of the table, scaled by the pace chosen in Settings (US-147).
export function paced(name: DelayName): number {
  return paceDelay(name, settings.pace);
}

// "full", "reduced" or "off": motion that travels only at full; fades at reduced; nothing at off.
export const motionFull = () => settings.effects === "full";
export const motionReduced = () => settings.effects !== "full";
