// "Was this game fun?" at the end of a match, and the link that reports a problem (US-245). The state
// `{ matches, askedAt, last }` lives on the device; the server only counts the answers, by day, game and language.
import { routeFor } from "$lib/models/routes";
import { KEYS, readJson, writeJson, type Store } from "$lib/storage";

export const FEEDBACK_KEY = KEYS.feedback;
export const FEEDBACK_COOLDOWN = 5;

export interface FeedbackState {
  matches: number;
  askedAt: number | null;
  last: string;
}

export const emptyFeedback = (): FeedbackState => ({ matches: 0, askedAt: null, last: "" });

export function countFeedbackMatch(state: FeedbackState, signature: string): FeedbackState {
  return state.last === signature ? state : { ...state, matches: state.matches + 1, last: signature };
}

// Asked at the first finished match, then again once FEEDBACK_COOLDOWN more were played since an answer or a dismissal.
export function shouldAskFun(state: FeedbackState): boolean {
  return state.askedAt === null || state.matches - state.askedAt >= FEEDBACK_COOLDOWN;
}

export const markAsked = (state: FeedbackState): FeedbackState => ({ ...state, askedAt: state.matches });

const isState = (stored: any): stored is FeedbackState => Boolean(stored) && Number.isFinite(stored.matches) && (stored.askedAt === null || Number.isFinite(stored.askedAt));

// A missing, corrupt or blocked storage starts the count again.
export function loadFeedback(storage: Store): FeedbackState {
  const stored = readJson(storage, FEEDBACK_KEY, null, isState);
  return stored ? { matches: stored.matches, askedAt: stored.askedAt, last: String(stored.last ?? "") } : emptyFeedback();
}

export function saveFeedback(storage: Store, state: FeedbackState): void {
  writeJson(storage, FEEDBACK_KEY, state);
}

// The body of an answer: the game and the language, nothing else.
export const funAnswer = (fun: boolean, variant: string, language: string) => ({ fun, variant, language });

// The GitHub issue a player opens to report a problem, prefilled with the version, the screen and the language. The
// screen is the name of the view, never the address: a table's id or an invitation code stays on the device. Without a
// repository on http(s) there is no link.
export function reportUrl({ repositoryUrl, version, path, language }: { repositoryUrl: unknown; version: unknown; path: string; language: string }): string | null {
  if (typeof repositoryUrl !== "string" || !/^https?:\/\//.test(repositoryUrl)) return null;
  const shown = typeof version === "string" && version.trim() ? version.trim() : "unknown";
  const body = `**Version:** ${shown}\n**Screen:** ${routeFor(path).view}\n**Language:** ${language}\n\n### What happened?\n\n`;
  return `${repositoryUrl.replace(/\/+$/, "")}/issues/new?${new URLSearchParams({ title: "", body })}`;
}
