// The avatars a player may wear at a seat in place of the initial of their name (US-235). The names are the server's
// (`beelot_table::seats::AVATARS`); a test keeps the two lists equal. `Avatar.svelte` draws each one.
export const AVATARS = ["bee", "fox", "owl", "cat", "bear", "frog", "penguin", "crown"] as const;
export type AvatarId = (typeof AVATARS)[number];

/** The avatar `value` names, or null for anything else (no choice, a name this page does not know). */
export function resolveAvatar(value: string | null | undefined): AvatarId | null {
  return AVATARS.find((avatar) => avatar === value) ?? null;
}
