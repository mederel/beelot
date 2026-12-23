// The routes of the single page and the view each one opens (US-116), and the tab each view belongs to (US-117). `sheet`
// names the sheet a route opens over its page (the setup sheet, US-118). The addresses are those of
// route-manifest.json, which the server reads too (US-268), and must not change: links, bookmarks and the Android app open
// them.
import manifest from "./route-manifest.json" with { type: "json" };

export type View =
  | "home"
  | "tables"
  | "join"
  | "friend"
  | "daily"
  | "tutorial"
  | "rules"
  | "settings"
  | "stats"
  | "leaderboard"
  | "privacy"
  | "table"
  | "hand"
  | "game-library"
  | "direct-deal"
  | "table-setup"
  | "not-found";
export type TablesPanel = "find" | "private" | "friends";
export type Tab = "play" | "tables" | "daily" | "progress" | "me";
export type SetupMode = "solo" | "pass" | "crew";

interface Entry {
  path: string;
  class: "spa" | "invite" | "redirect" | "server-only";
  view?: View;
  tab?: Tab | null;
  sheet?: "setup";
  mode?: SetupMode;
  tablePhase?: "auction" | "online";
  /** The panel of the Tables page this address opens (US-273). */
  panel?: TablesPanel;
  /** The values a `{slug}` may take. */
  slugs?: string[];
}

// The entries the page shows itself; a redirect or a server's page is left to the browser.
const shown = (manifest.routes as Entry[]).filter((entry) => entry.class === "spa" || entry.class === "invite");
const fixedRoutes = new Map(shown.filter((entry) => !entry.path.includes("{")).map((entry) => [entry.path, entry]));
// Paths that end in an id (a table, an invite code, a shared hand): what precedes it, and the entry.
const idRoutes = shown.filter((entry) => entry.path.includes("{")).map((entry) => [entry.path.slice(0, entry.path.indexOf("{")), entry] as const);

export const tabs: { id: Tab; label: string; href: string }[] = [
  { id: "play", label: "Play", href: "/" },
  // Tables has its own page (US-273); Daily is one hub (US-274).
  { id: "tables", label: "Tables", href: "/tables" },
  { id: "daily", label: "Daily", href: "/daily" },
  { id: "progress", label: "Progress", href: "/stats" },
  { id: "me", label: "Me", href: "/settings" }
];

export interface Route {
  view: View;
  tab: Tab | null;
  sheet: "setup" | null;
  phase: "auction" | "online" | null;
  params: { id?: string; mode?: SetupMode; variant?: string; panel?: "matches" };
  /** Only set for the Tables view, so the other views keep their exact shape. */
  panel?: TablesPanel;
}

function match(path: string): { entry: Entry; id?: string } | null {
  const pathname = path.split(/[?#]/, 1)[0];
  const fixed = fixedRoutes.get(pathname);
  if (fixed) return { entry: fixed };
  for (const [prefix, entry] of idRoutes) {
    const id = pathname.slice(prefix.length);
    if (pathname.startsWith(prefix) && id && !id.includes("/") && (entry.slugs?.includes(id) ?? true)) return { entry, id };
  }
  return null;
}

export function routeFor(path: string): Route {
  const found = match(path);
  // Not found keeps the navigation, on the Play tab, so that there is a way out.
  if (!found) return { view: "not-found", tab: "play", sheet: null, phase: null, params: {} };
  const { view = "not-found", tab = null, sheet = null, mode, tablePhase = null } = found.entry;
  if (view === "table-setup") {
    const asked = new URLSearchParams(path.split("#")[0].split("?")[1] ?? "").get("mode");
    return { view, tab, sheet, phase: tablePhase, params: { variant: found.id, mode: asked === "pass" || asked === "crew" ? asked : "solo" } };
  }
  const route: Route = { view, tab, sheet, phase: tablePhase, params: found.id ? { id: found.id } : mode ? { mode } : {} };
  if (view === "rules") {
    const game = new URLSearchParams(path.split("#")[0].split("?")[1] ?? "").get("game");
    if (game) route.params.variant = game;
  }
  // Overview and Matches are two addresses of the statistics (US-276); anything but "matches" is Overview.
  if (view === "stats" && new URLSearchParams(path.split("#")[0].split("?")[1] ?? "").get("panel") === "matches") route.params.panel = "matches";
  if (view === "tables") route.panel = panelOf(path, found.entry);
  return route;
}

// The panel of the Tables page (US-273): the ?panel= query wins, then the entry's own panel, then Find game.
function panelOf(path: string, entry: Entry): TablesPanel {
  const asked = new URLSearchParams(path.split("#")[0].split("?")[1] ?? "").get("panel");
  if (asked === "find" || asked === "private" || asked === "friends") return asked;
  return entry.panel ?? "find";
}

export function isKnownRoute(path: string): boolean {
  return match(path) !== null;
}
