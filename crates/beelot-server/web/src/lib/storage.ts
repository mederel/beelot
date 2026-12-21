// Everything Beelot keeps in the browser (US-194): the names of the keys, and reads and writes that survive a storage the
// browser disables (a private window, blocked site data) or fills. No other file calls `localStorage` or `sessionStorage`
// or writes a `beelot.*` name (a test checks), and the privacy policy lists these keys (a test checks that too).
//
// The names are the players' data: a browser that stored a choice under `beelot.theme` before this module existed still
// finds it there. A key is added here, then in the policy's "storage" section.

// On the device, kept between visits.
export const KEYS = {
  language: "beelot.language",
  soundEnabled: "beelot.sound-enabled",
  musicEnabled: "beelot.music-enabled",
  musicVolume: "beelot.music-volume",
  vibration: "beelot.vibration",
  theme: "beelot.theme",
  effects: "beelot.effects",
  // The older "reduce motion" setting: read when no effects level is stored, removed once the level is chosen.
  reducedMotion: "beelot.reduced-motion",
  pace: "beelot.pace",
  // The size of the text of the whole interface (US-236): normal, large or extra large.
  textSize: "beelot.text-size",
  // The faces of the cards (US-220, US-235): French, Belgian, Spanish or Swiss (Swiss in a Jass game only).
  cardFaces: "beelot.card-faces",
  // The avatar the player's seat wears (US-235); absent shows the initial.
  avatar: "beelot.avatar",
  reactionsEnabled: "beelot.reactions-enabled",
  botComments: "beelot.bot-comments",
  // "Confirm before playing" (US-270): the first tap lifts a card and the second plays it; off by default, a single tap plays.
  confirmPlay: "beelot.confirm-play",
  // Opt-in browser notifications (US-228): off until the player turns them on in Settings.
  notifications: "beelot.notifications",
  unlockedThemes: "beelot.unlocked-themes",
  tutorialSeen: "beelot.tutorial-seen",
  // The coached lessons finished (US-199).
  tutorialLessons: "beelot.tutorial-lessons",
  // The goals' ledger of a guest, and the offer to create an account.
  goals: "beelot.goals",
  accountOffer: "beelot.account-offer",
  // The matches counted since the last "was this game fun?" (US-245), so the question does not come back at once.
  feedback: "beelot.feedback",
  // The solo match and the online seats the player can resume: they hold the table id and the player token.
  resume: "beelot.resume",
  resumeOnline: "beelot.resume-online",
  // The solo setup of an earlier version, read when the new key is empty.
  legacySoloSetup: "beelot.bot-game",
  // The setups of the games created with success, per mode and variant (US-268).
  setupMemorySolo: "beelot.setup-memory-solo",
  setupMemoryPass: "beelot.setup-memory-pass",
  setupMemoryCrew: "beelot.setup-memory-crew",
  // The latest games created, newest first, and the variants the player starred (US-268).
  recentGames: "beelot.recent-games",
  favoriteGames: "beelot.favorite-games",
  // Day, night or what the system asks for (US-255); /scheme.js reads it before the page is painted.
  colorScheme: "beelot.color-scheme"
} as const;

// The setup sheet's last choices, one key per mode.
export const setupKey = (mode: string): string => `beelot.setup.${mode}`;
export const setupMemoryKey = (mode: "solo" | "pass" | "crew"): string => ({ solo: KEYS.setupMemorySolo, pass: KEYS.setupMemoryPass, crew: KEYS.setupMemoryCrew })[mode];

// For this tab only.
export const SESSION_KEYS = {
  tableTokens: "beelot.table-tokens",
  privateTableSession: "beelot.private-table-session",
  greeted: "beelot.greeted"
} as const;

export const LOCAL_KEYS: string[] = Object.values(KEYS);

// What the helpers of the models need from a storage: the browser's, or a stand-in in a test.
export interface Store {
  getItem(key: string): string | null;
  /** The app's stores answer true when the value was kept, or removed; only that counts as done (see writeJson). */
  setItem(key: string, value: string): unknown;
  removeItem(key: string): unknown;
}

function area(name: "localStorage" | "sessionStorage"): Storage | null {
  try {
    return globalThis[name] ?? null;
  } catch {
    return null;
  }
}

// The browser's storage, looked up on every use: a choice that cannot be read is absent, one that cannot be written lasts
// for the page only.
function browser(name: "localStorage" | "sessionStorage"): Store {
  return {
    getItem(key) {
      try {
        return area(name)?.getItem(key) ?? null;
      } catch {
        return null;
      }
    },
    setItem(key, value) {
      try {
        const storage = area(name);
        storage?.setItem(key, value);
        return Boolean(storage);
      } catch {
        /* disabled or full: the value lasts for this page only */
        return false;
      }
    },
    removeItem(key) {
      try {
        const storage = area(name);
        storage?.removeItem(key);
        return Boolean(storage);
      } catch {
        /* disabled: nothing to remove */
        return false;
      }
    }
  };
}

export const local: Store = browser("localStorage");
export const session: Store = browser("sessionStorage");

// A stored JSON value. A missing, corrupt or unreadable one, or one that `valid` refuses, gives `fallback`.
export function readJson<T, F = T>(store: Store, key: string, fallback: F, valid?: (value: unknown) => value is T): T | F {
  try {
    const raw = store.getItem(key);
    if (raw === null) return fallback;
    const value: unknown = JSON.parse(raw);
    return valid && !valid(value) ? fallback : (value as T);
  } catch {
    return fallback;
  }
}

// Says whether the value was kept: false when the storage is disabled or full.
export function writeJson(store: Store, key: string, value: unknown): boolean {
  try {
    return store.setItem(key, JSON.stringify(value)) === true;
  } catch {
    return false;
  }
}

export function removeKey(store: Store, key: string): boolean {
  try {
    return store.removeItem(key) === true;
  } catch {
    return false;
  }
}

/** Whether a choice can be kept: a key is written back as it was, or written and removed. */
export function canRemember(store: Store): boolean {
  try {
    const held = store.getItem(KEYS.recentGames);
    if (store.setItem(KEYS.recentGames, held ?? "[]") !== true) return false;
    if (held === null) store.removeItem(KEYS.recentGames);
    return true;
  } catch {
    return false;
  }
}
