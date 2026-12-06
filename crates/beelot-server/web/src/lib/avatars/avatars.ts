// The avatars a player may wear at a seat in place of the initial of their name (US-235). The names are the server's
// (`beelot_table::seats::AVATARS`); a test keeps the two lists equal. `Avatar.svelte` draws each one.
export const AVATARS = ["bee", "fox", "owl", "cat", "bear", "frog", "penguin", "crown"] as const;
export type AvatarId = (typeof AVATARS)[number];

/** The avatar `value` names, or null for anything else (no choice, a name this page does not know). */
export function resolveAvatar(value: string | null | undefined): AvatarId | null {
  return AVATARS.find((avatar) => avatar === value) ?? null;
}

/** The colour behind each avatar's drawing, there at once while the drawings load (`avatar-art.ts`). */
export const AVATAR_COLOURS: Record<AvatarId, string> = {
  bee: "#ffd23f",
  fox: "#ffa45c",
  owl: "#9b87ea",
  cat: "#7ee0c8",
  bear: "#ffb3c1",
  frog: "#a5e88f",
  penguin: "#86cbff",
  crown: "#43377a"
};
