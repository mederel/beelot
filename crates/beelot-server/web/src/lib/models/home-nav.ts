// The home page's sticky navigation (US-250): the four entries and which section is in view.

/** A section of the home page the bar scrolls to. */
export type HomeAnchor = "play" | "private" | "learn";

export interface HomeNavItem {
  /** The text, a key of the dictionaries. */
  label: string;
  /** The section it scrolls to, or null when the entry opens another page. */
  anchor: HomeAnchor | null;
  href: string;
}

export const HOME_NAV: readonly HomeNavItem[] = [
  { label: "Play", anchor: "play", href: "#play" },
  { label: "Learn", anchor: "learn", href: "#learn" },
  { label: "Rules reference", anchor: null, href: "/rules" },
  { label: "Private tables", anchor: "private", href: "#private" }
];

/** The page's order from the top: what decides which section is in view. */
const ORDER: readonly HomeAnchor[] = ["play", "private", "learn"];

/**
 * The section in view: the last one whose top has passed `line` (the bar's bottom edge). At the end of the page the last
 * section wins, since a short one at the bottom can never reach the line. Ties go to the first in the page's order.
 */
export function activeAnchor(tops: Record<HomeAnchor, number>, line: number, atEnd: boolean): HomeAnchor {
  if (atEnd) return "learn";
  let found: HomeAnchor = "play";
  for (const anchor of ORDER) if (tops[anchor] <= line && tops[anchor] > tops[found]) found = anchor;
  return found;
}
